import { createGlobalState } from '@vueuse/core';
import { computed, ref, shallowRef, triggerRef } from 'vue';
import type { Game, GameExecutable } from '@/types/types';
import { pickDefaultExecutable, toPayloadExecutable } from '@/utils/executables';
import { useGlobalState } from './app-state';
import { useFetchGameList } from './fetch-gamelist';
import { useGameLibrary } from './game-library';
import { createFakeGame, formatError, startFakeGame, stopFakeGame } from './game-runner';

/** D'où la rotation tire les jeux à enchaîner. */
export const RotationSource = {
    /** Uniquement « Ma liste », en boucle si le nombre demandé la dépasse. */
    LIST: 'list',
    /** « Ma liste » d'abord, puis des jeux tirés au hasard pour atteindre le nombre. */
    LIST_THEN_RANDOM: 'list-then-random',
    /** Uniquement des jeux tirés au hasard dans le catalogue Discord. */
    RANDOM: 'random',
} as const;
export type RotationSource = typeof RotationSource[keyof typeof RotationSource];

export const ROTATION_SOURCE_LABELS: Record<RotationSource, string> = {
    [RotationSource.LIST]: 'Ma liste',
    [RotationSource.LIST_THEN_RANDOM]: 'Ma liste, puis au hasard',
    [RotationSource.RANDOM]: 'Au hasard dans le catalogue',
};

export const ROTATION_SOURCE_HINTS: Record<RotationSource, string> = {
    [RotationSource.LIST]: 'Enchaîne les jeux ajoutés à votre liste. Si le nombre demandé la dépasse, la liste est reparcourue.',
    [RotationSource.LIST_THEN_RANDOM]: 'Commence par votre liste, puis complète avec des jeux vérifiés tirés au hasard.',
    [RotationSource.RANDOM]: 'Ignore votre liste et tire des jeux vérifiés au hasard dans tout le catalogue Discord.',
};

export type RotationStepStatus = 'pending' | 'running' | 'done' | 'failed' | 'skipped';

export interface RotationStep {
    game: Game;
    /** Exécutable déjà préparé pour le backend Rust. */
    executable: GameExecutable;
    durationMs: number;
    status: RotationStepStatus;
}

/** Bornes des réglages, alignées sur ce que Discord accepte raisonnablement. */
export const ROTATION_LIMITS = {
    minMinutes: 1,
    maxMinutes: 600,
    minCount: 1,
    maxCount: 100,
} as const;

type WaitReason = 'elapsed' | 'skipped' | 'stopped';

const MINUTE_MS = 60_000;

/** Tire `count` éléments distincts au hasard (mélange de Fisher-Yates partiel). */
function sample<T>(pool: readonly T[], count: number): T[] {
    const copy = pool.slice();
    const picked: T[] = [];
    while (picked.length < count && copy.length > 0) {
        const index = Math.floor(Math.random() * copy.length);
        picked.push(copy.splice(index, 1)[0]);
    }
    return picked;
}

export const useRotation = createGlobalState(() => {
    const { addLog } = useGlobalState();
    const { gameList } = useGameLibrary();
    const { gameDB } = useFetchGameList();

    /* -------------------------------------------------------------- */
    /* Réglages                                                        */
    /* -------------------------------------------------------------- */
    const minMinutes = ref(5);
    const maxMinutes = ref(10);
    const count = ref(10);
    const source = ref<RotationSource>(RotationSource.LIST);

    /* -------------------------------------------------------------- */
    /* Déroulement                                                     */
    /* -------------------------------------------------------------- */
    // shallowRef + triggerRef : les etapes sont mutees en place (statut), on
    // signale explicitement les changements plutot que de rendre 100 objets
    // profondement reactifs.
    const steps = shallowRef<RotationStep[]>([]);
    const currentIndex = ref(-1);
    const isRunning = ref(false);
    const stepStartedAt = ref(0);
    const now = ref(Date.now());
    const error = ref<string | null>(null);

    let ticker: number | null = null;
    let waitTimer: number | null = null;
    let releaseWait: ((reason: WaitReason) => void) | null = null;
    let stopRequested = false;

    const currentStep = computed(() => steps.value[currentIndex.value] ?? null);
    const nextStep = computed(() => steps.value[currentIndex.value + 1] ?? null);
    const completedCount = computed(
        () => steps.value.filter(step => step.status === 'done' || step.status === 'skipped').length,
    );

    const stepElapsedMs = computed(() => {
        if (!currentStep.value || !stepStartedAt.value) return 0;
        return Math.max(0, now.value - stepStartedAt.value);
    });

    const stepRemainingMs = computed(() => {
        if (!currentStep.value) return 0;
        return Math.max(0, currentStep.value.durationMs - stepElapsedMs.value);
    });

    const stepProgress = computed(() => {
        if (!currentStep.value?.durationMs) return 0;
        return Math.min(1, stepElapsedMs.value / currentStep.value.durationMs);
    });

    /** Temps restant sur l'ensemble du cycle, étape en cours comprise. */
    const totalRemainingMs = computed(() => {
        const upcoming = steps.value
            .slice(currentIndex.value + 1)
            .reduce((total, step) => total + step.durationMs, 0);
        return upcoming + stepRemainingMs.value;
    });

    const plannedTotalMs = computed(
        () => steps.value.reduce((total, step) => total + step.durationMs, 0),
    );

    /* -------------------------------------------------------------- */
    /* Construction de la file                                         */
    /* -------------------------------------------------------------- */

    /** Jeux du catalogue disposant d'au moins un exécutable Windows exploitable. */
    function eligibleCatalogue() {
        return gameDB.value.filter(game => pickDefaultExecutable(game) !== null);
    }

    /** Durée aléatoire de l'étape, en millisecondes, arrondie à la seconde. */
    function randomDurationMs() {
        const low = Math.min(minMinutes.value, maxMinutes.value);
        const high = Math.max(minMinutes.value, maxMinutes.value);
        const minutes = low + Math.random() * (high - low);
        return Math.round(minutes * MINUTE_MS / 1000) * 1000;
    }

    function toStep(game: Game): RotationStep | null {
        const executable = pickDefaultExecutable(game);
        if (!executable) return null;
        return {
            game,
            executable: toPayloadExecutable(executable),
            durationMs: randomDurationMs(),
            status: 'pending',
        };
    }

    /** Jeux retenus pour un cycle, dans l'ordre de passage. */
    function pickGames(): Game[] {
        const wanted = count.value;
        const fromList = gameList.value.filter(game => pickDefaultExecutable(game) !== null);

        if (source.value === RotationSource.RANDOM) {
            return sample(eligibleCatalogue(), wanted);
        }

        if (source.value === RotationSource.LIST) {
            if (fromList.length === 0) return [];
            // La liste est reparcourue autant de fois que necessaire.
            return Array.from({ length: wanted }, (_, i) => fromList[i % fromList.length]);
        }

        // LIST_THEN_RANDOM : la liste d'abord, puis un complement aleatoire.
        const picked = fromList.slice(0, wanted);
        const missing = wanted - picked.length;
        if (missing <= 0) return picked;

        const alreadyPicked = new Set(picked.map(game => game.id));
        const pool = eligibleCatalogue().filter(game => !alreadyPicked.has(game.id));
        return [...picked, ...sample(pool, missing)];
    }

    /** Message d'erreur si les réglages ne permettent pas de démarrer. */
    function validate(): string | null {
        if (minMinutes.value < ROTATION_LIMITS.minMinutes) {
            return `La durée minimale doit être d'au moins ${ROTATION_LIMITS.minMinutes} minute.`;
        }
        if (maxMinutes.value < minMinutes.value) {
            return 'La durée maximale doit être supérieure ou égale à la durée minimale.';
        }
        if (maxMinutes.value > ROTATION_LIMITS.maxMinutes) {
            return `La durée maximale ne peut pas dépasser ${ROTATION_LIMITS.maxMinutes} minutes.`;
        }
        if (count.value < ROTATION_LIMITS.minCount || count.value > ROTATION_LIMITS.maxCount) {
            return `Le nombre de jeux doit être compris entre ${ROTATION_LIMITS.minCount} et ${ROTATION_LIMITS.maxCount}.`;
        }
        if (source.value !== RotationSource.RANDOM && gameList.value.length === 0) {
            return 'Votre liste est vide : ajoutez un jeu depuis l\'accueil ou choisissez une autre source.';
        }
        return null;
    }

    /**
     * Reporte l'état sur les objets d'origine.
     *
     * `step.executable` est une copie enrichie : sans cela, un jeu de « Ma liste »
     * lancé par la rotation apparaîtrait « en cours » dans la colonne de gauche
     * de l'accueil tout en proposant encore « Lancer » sur sa ligne d'exécutable.
     */
    function markGameState(step: RotationStep, running: boolean) {
        step.game.is_running = running;
        if (running) step.game.is_installed = true;

        const original = step.game.executables?.find(item => item.name === step.executable.name);
        if (original) {
            original.is_running = running;
            if (running) original.is_installed = true;
        }
    }

    /* -------------------------------------------------------------- */
    /* Attente interruptible                                           */
    /* -------------------------------------------------------------- */
    function waitFor(ms: number) {
        return new Promise<WaitReason>(resolve => {
            // L'arret a pu etre demande pendant l'installation ou le lancement,
            // alors qu'aucune attente n'etait encore en cours : sans ce test,
            // l'etape repartirait pour sa duree complete.
            if (stopRequested) {
                resolve('stopped');
                return;
            }
            releaseWait = resolve;
            waitTimer = window.setTimeout(() => endWait('elapsed'), ms);
        });
    }

    function endWait(reason: WaitReason) {
        if (waitTimer !== null) {
            clearTimeout(waitTimer);
            waitTimer = null;
        }
        const resolve = releaseWait;
        releaseWait = null;
        resolve?.(reason);
    }

    function startTicker() {
        stopTicker();
        now.value = Date.now();
        ticker = window.setInterval(() => { now.value = Date.now(); }, 1000);
    }

    function stopTicker() {
        if (ticker !== null) {
            clearInterval(ticker);
            ticker = null;
        }
    }

    /* -------------------------------------------------------------- */
    /* Actions                                                         */
    /* -------------------------------------------------------------- */
    async function start() {
        if (isRunning.value) return;

        error.value = validate();
        if (error.value) {
            addLog('error', `Rotation impossible : ${error.value}`);
            return;
        }

        const games = pickGames();
        const built = games.map(toStep).filter((step): step is RotationStep => step !== null);

        if (built.length === 0) {
            error.value = 'Aucun jeu exploitable trouvé pour cette source.';
            addLog('error', `Rotation impossible : ${error.value}`);
            return;
        }

        if (built.length < count.value) {
            addLog('warning', `Rotation : ${built.length} jeu(x) exploitables sur les ${count.value} demandés.`);
        }

        steps.value = built;
        currentIndex.value = -1;
        stopRequested = false;
        isRunning.value = true;
        startTicker();

        addLog(`Rotation démarrée : ${built.length} jeu(x), ${formatDuration(plannedTotalMs.value)} au total.`);

        await run();
    }

    async function run() {
        for (let index = 0; index < steps.value.length; index++) {
            if (stopRequested) break;

            currentIndex.value = index;
            const step = steps.value[index];
            step.status = 'running';
            stepStartedAt.value = Date.now();
            now.value = Date.now();
            triggerRef(steps);

            const position = `${index + 1}/${steps.value.length}`;

            try {
                await createFakeGame(step.game, step.executable);
                await startFakeGame(step.game, step.executable);
            } catch (e) {
                step.status = 'failed';
                triggerRef(steps);
                addLog('error', `Rotation ${position} — échec du lancement de ${step.game.name} : ${formatError(e)}`);
                continue;
            }

            // Le jeu vient peut-etre de « Ma liste » : l'accueil doit le montrer
            // comme en cours puisqu'il s'agit du meme objet.
            markGameState(step, true);

            addLog(`Rotation ${position} — ${step.game.name} lancé pour ${formatDuration(step.durationMs)}.`);

            const reason = await waitFor(step.durationMs);

            try {
                await stopFakeGame(step.executable);
            } catch (e) {
                addLog('warning', `Rotation ${position} — arrêt de ${step.game.name} : ${formatError(e)}`);
            }
            markGameState(step, false);

            if (reason === 'stopped') {
                step.status = 'pending';
                triggerRef(steps);
                break;
            }

            step.status = reason === 'skipped' ? 'skipped' : 'done';
            triggerRef(steps);
            if (reason === 'skipped') {
                addLog(`Rotation ${position} — ${step.game.name} passé manuellement.`);
            }
        }

        finish();
    }

    function finish() {
        const interrupted = stopRequested;
        stopTicker();
        isRunning.value = false;
        currentIndex.value = -1;
        stepStartedAt.value = 0;
        stopRequested = false;

        addLog(interrupted
            ? `Rotation interrompue après ${completedCount.value} jeu(x).`
            : `Rotation terminée : ${completedCount.value} jeu(x) enchaînés.`);
    }

    /** Interrompt la rotation et arrête le jeu en cours. */
    function stop() {
        if (!isRunning.value) return;
        stopRequested = true;
        endWait('stopped');
    }

    /** Termine l'étape en cours immédiatement et passe à la suivante. */
    function skip() {
        if (!isRunning.value) return;
        endWait('skipped');
    }

    /** Vide la file affichée, une fois la rotation terminée. */
    function reset() {
        if (isRunning.value) return;
        steps.value = [];
        currentIndex.value = -1;
        error.value = null;
    }

    return {
        // reglages
        minMinutes,
        maxMinutes,
        count,
        source,
        // deroulement
        steps,
        currentIndex,
        currentStep,
        nextStep,
        completedCount,
        isRunning,
        error,
        stepElapsedMs,
        stepRemainingMs,
        stepProgress,
        totalRemainingMs,
        plannedTotalMs,
        // actions
        start,
        stop,
        skip,
        reset,
    };
});

/** Formate une durée en `1 h 05 min`, `7 min 30 s`, `2 min` ou `45 s`. */
export function formatDuration(ms: number) {
    const totalSeconds = Math.max(0, Math.round(ms / 1000));
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = Math.floor((totalSeconds % 3600) / 60);
    const seconds = totalSeconds % 60;

    if (hours > 0) return `${hours} h ${String(minutes).padStart(2, '0')} min`;
    // Les durées rondes sont la norme ici : « 2 min » plutôt que « 2 min 00 s ».
    if (minutes > 0) {
        return seconds === 0 ? `${minutes} min` : `${minutes} min ${String(seconds).padStart(2, '0')} s`;
    }
    return `${seconds} s`;
}

/** Formate un compte à rebours en `MM:SS` ou `H:MM:SS`. */
export function formatCountdown(ms: number) {
    const totalSeconds = Math.max(0, Math.round(ms / 1000));
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = Math.floor((totalSeconds % 3600) / 60);
    const seconds = totalSeconds % 60;

    const base = `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`;
    return hours > 0 ? `${hours}:${base}` : base;
}
