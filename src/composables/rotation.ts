import { createGlobalState } from '@vueuse/core';
import { computed, ref, shallowRef, triggerRef } from 'vue';
import type { Game, GameExecutable } from '@/types/types';
import { pickDefaultExecutable, toPayloadExecutable } from '@/utils/executables';
import { formatDuration } from '@/utils/duration';
import { useI18n } from '@/i18n';
import { useGlobalState } from './app-state';
import { useFetchGameList } from './fetch-gamelist';
import { useGameLibrary } from './game-library';
import { createFakeGame, formatError, startFakeGame, stopFakeGame } from './game-runner';

/** Where the rotation takes its games from. */
export const RotationSource = {
    /** Only "My list", repeated if more games are requested than it contains. */
    LIST: 'list',
    /** "My list" first, then random games until the requested number is reached. */
    LIST_THEN_RANDOM: 'list-then-random',
    /** Only random games from the Discord catalogue. */
    RANDOM: 'random',
} as const;
export type RotationSource = typeof RotationSource[keyof typeof RotationSource];

export type RotationStepStatus = 'pending' | 'running' | 'done' | 'failed' | 'skipped';

/** One game of the rotation. */
export interface RotationStep {
    game: Game;
    /** Executable already prepared for the Rust side. */
    executable: GameExecutable;
    durationMs: number;
    status: RotationStepStatus;
}

/**
 * Limits of the settings.
 *
 * At most 24 games of 60 minutes: a rotation never lasts more than 24 hours.
 */
export const ROTATION_LIMITS = {
    minMinutes: 1,
    maxMinutes: 60,
    minCount: 1,
    maxCount: 24,
} as const;

type WaitReason = 'elapsed' | 'skipped' | 'stopped';

const MINUTE_MS = 60_000;

/** Picks `count` different items at random. */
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
    const { t } = useI18n();

    /* -------------------------------------------------------------- */
    /* Settings                                                        */
    /* -------------------------------------------------------------- */
    const minMinutes = ref(5);
    const maxMinutes = ref(10);
    const count = ref(10);
    const source = ref<RotationSource>(RotationSource.LIST);

    /* -------------------------------------------------------------- */
    /* Progress                                                        */
    /* -------------------------------------------------------------- */
    // Vue does not watch the content of `steps`: after changing the status of a
    // step, call `triggerRef(steps)` to refresh the screen.
    const steps = shallowRef<RotationStep[]>([]);
    const currentIndex = ref(-1);
    const isRunning = ref(false);
    const stepStartedAt = ref(0);
    const now = ref(Date.now());

    // The error is stored as a function so that it follows a change of language.
    const errorText = shallowRef<(() => string) | null>(null);
    const error = computed(() => errorText.value?.() ?? null);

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

    /** Progress of the current game, from 0 to 1. */
    const stepProgress = computed(() => {
        if (!currentStep.value?.durationMs) return 0;
        return Math.min(1, stepElapsedMs.value / currentStep.value.durationMs);
    });

    /** Time left for the whole rotation, including the current game. */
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
    /* Building the queue                                              */
    /* -------------------------------------------------------------- */

    /** Games of the catalogue that have at least one usable Windows executable. */
    function eligibleCatalogue() {
        return gameDB.value.filter(game => pickDefaultExecutable(game) !== null);
    }

    /** Random time between the two limits, rounded to the second. */
    function randomDurationMs() {
        const minutes = minMinutes.value + Math.random() * (maxMinutes.value - minMinutes.value);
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

    /** Games of the rotation, in the order they will run. */
    function pickGames(): Game[] {
        const wanted = count.value;
        const fromList = gameList.value.filter(game => pickDefaultExecutable(game) !== null);

        if (source.value === RotationSource.RANDOM) {
            return sample(eligibleCatalogue(), wanted);
        }

        if (source.value === RotationSource.LIST) {
            if (fromList.length === 0) return [];
            return Array.from({ length: wanted }, (_, i) => fromList[i % fromList.length]);
        }

        // "My list, then random"
        const picked = fromList.slice(0, wanted);
        const missing = wanted - picked.length;
        if (missing <= 0) return picked;

        const alreadyPicked = new Set(picked.map(game => game.id));
        const pool = eligibleCatalogue().filter(game => !alreadyPicked.has(game.id));
        return [...picked, ...sample(pool, missing)];
    }

    /**
     * Checks the settings before starting. Returns the error to display, or `null`.
     *
     * The input fields already enforce the limits. They are checked again here so
     * that no other part of the application can start an endless rotation.
     */
    function validate(): (() => string) | null {
        const { minMinutes: lowest, maxMinutes: highest, minCount, maxCount } = ROTATION_LIMITS;

        if (![minMinutes.value, maxMinutes.value, count.value].every(Number.isInteger)) {
            return () => t.value.rotation.errors.notWholeNumbers;
        }
        if (minMinutes.value < lowest) {
            return () => t.value.rotation.errors.minTooLow(lowest);
        }
        if (maxMinutes.value < minMinutes.value) {
            return () => t.value.rotation.errors.maxBelowMin;
        }
        if (maxMinutes.value > highest) {
            return () => t.value.rotation.errors.maxTooHigh(highest);
        }
        if (count.value < minCount || count.value > maxCount) {
            return () => t.value.rotation.errors.countOutOfRange(minCount, maxCount);
        }
        if (source.value !== RotationSource.RANDOM && gameList.value.length === 0) {
            return () => t.value.rotation.errors.emptyList;
        }
        return null;
    }

    /** Shows `text` under the settings and writes it in the log. */
    function refuseToStart(text: () => string) {
        errorText.value = text;
        addLog('error', t.value.events.rotationImpossible(text()));
    }

    /**
     * Marks a game as running (or stopped) everywhere in the application.
     *
     * `step.executable` is a copy. The original is updated too, so that the Home
     * page shows "Stop" instead of "Start" for a game launched by the rotation.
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
    /* Waiting                                                         */
    /* -------------------------------------------------------------- */

    /** Waits for `ms`, unless the user skips the game or stops the rotation. */
    function waitFor(ms: number) {
        return new Promise<WaitReason>(resolve => {
            // "Stop" may have been clicked while the game was still starting.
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

    /** Refreshes the countdown every second. */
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

        errorText.value = null;
        const problem = validate();
        if (problem) {
            refuseToStart(problem);
            return;
        }

        const built = pickGames().map(toStep).filter((step): step is RotationStep => step !== null);
        if (built.length === 0) {
            refuseToStart(() => t.value.rotation.errors.noUsableGame);
            return;
        }

        if (built.length < count.value) {
            addLog('warning', t.value.events.rotationShorter(built.length, count.value));
        }

        steps.value = built;
        currentIndex.value = -1;
        stopRequested = false;
        isRunning.value = true;
        startTicker();

        addLog(t.value.events.rotationStarted(built.length, formatDuration(plannedTotalMs.value)));

        await run();
    }

    /** Runs the games of the queue one after the other. */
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
            const name = step.game.name;

            try {
                await createFakeGame(step.game, step.executable);
                await startFakeGame(step.game, step.executable);
            } catch (e) {
                // One faulty game must not interrupt the whole rotation.
                step.status = 'failed';
                triggerRef(steps);
                addLog('error', t.value.events.rotationGameFailed(position, name, formatError(e)));
                continue;
            }

            markGameState(step, true);
            addLog(t.value.events.rotationGameStarted(position, name, formatDuration(step.durationMs)));

            const reason = await waitFor(step.durationMs);

            try {
                await stopFakeGame(step.executable);
            } catch (e) {
                addLog('warning', t.value.events.rotationStopFailed(position, name, formatError(e)));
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
                addLog(t.value.events.rotationGameSkipped(position, name));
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
            ? t.value.events.rotationInterrupted(completedCount.value)
            : t.value.events.rotationFinished(completedCount.value));
    }

    /** Stops the rotation and the current game. */
    function stop() {
        if (!isRunning.value) return;
        stopRequested = true;
        endWait('stopped');
    }

    /** Ends the current game now and moves on to the next one. */
    function skip() {
        if (!isRunning.value) return;
        endWait('skipped');
    }

    /** Clears the queue shown on screen, once the rotation is over. */
    function reset() {
        if (isRunning.value) return;
        steps.value = [];
        currentIndex.value = -1;
        errorText.value = null;
    }

    return {
        // settings
        minMinutes,
        maxMinutes,
        count,
        source,
        // progress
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
