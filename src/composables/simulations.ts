import { createGlobalState, useStorage } from '@vueuse/core';
import { computed, ref, watch } from 'vue';
import type { Game, GameExecutable } from '@/types/types';
import { supportedExecutables, toSegments } from '@/utils/executables';
import { useI18n } from '@/i18n';
import { useGlobalState } from './app-state';
import { useGameLibrary } from './game-library';
import { createFakeGame, formatError, listRunningGames, startFakeGame, stopFakeGame } from './game-runner';

/** Limits of the automatic stop, in minutes. */
export const AUTO_STOP_LIMITS = { min: 1, max: 60, default: 15 } as const;

/** Time between two checks of the simulations that are really running, in seconds. */
const CHECK_EVERY = 3;

/** Same form as the paths returned by `listRunningGames`. Windows ignores the case. */
function simulationPath(game: Game, executable: GameExecutable) {
    return [game.id, ...toSegments(executable)].join('/').toLowerCase();
}

/**
 * Games started from the Home page, and state of all the simulations.
 *
 * The state follows what is really running on the computer: closing a simulation
 * window by hand, or restarting the application, is noticed.
 */
export const useSimulations = createGlobalState(() => {
    const { addLog } = useGlobalState();
    const { gameList } = useGameLibrary();
    const { t } = useI18n();

    /* -------------------------------------------------------------- */
    /* Automatic stop                                                  */
    /* -------------------------------------------------------------- */
    const autoStopEnabled = useStorage('dqc:auto-stop', true);
    const autoStopMinutes = useStorage<number>('dqc:auto-stop-minutes', AUTO_STOP_LIMITS.default);

    // The saved value may come from another version, or have been edited by hand.
    const isAllowed = Number.isInteger(autoStopMinutes.value)
        && autoStopMinutes.value >= AUTO_STOP_LIMITS.min
        && autoStopMinutes.value <= AUTO_STOP_LIMITS.max;
    if (!isAllowed) autoStopMinutes.value = AUTO_STOP_LIMITS.default;

    const now = ref(Date.now());

    /** Time left before an automatic stop, or `null` when there is none. */
    function remainingMs(executable: GameExecutable) {
        if (!executable.stops_at) return null;
        return Math.max(0, executable.stops_at - now.value);
    }

    /** Same, for a whole game. */
    function gameRemainingMs(game: Game) {
        const running = game.executables.find(executable => executable.stops_at);
        return running ? remainingMs(running) : null;
    }

    /* -------------------------------------------------------------- */
    /* State of the simulations                                        */
    /* -------------------------------------------------------------- */
    const isSimulated = (game: Game) => game.executables.some(executable => executable.is_running);

    const isAnyRunning = computed(() => gameList.value.some(isSimulated));

    // Counts the changes, to recognise a check that started before the last one.
    let changes = 0;

    /** Marks an executable of "My list" as running or stopped. */
    function markRunning(gameId: string, executableName: string, running: boolean, stopsAt?: number) {
        changes++;
        const game = gameList.value.find(item => item.id === gameId);
        const executable = game?.executables.find(item => item.name === executableName);
        if (!executable) return;
        executable.is_running = running;
        executable.stops_at = running ? stopsAt : undefined;
        now.value = Date.now();
    }

    /** Compares the list with what is really running, and corrects it if needed. */
    async function refresh() {
        const changesBefore = changes;
        let running: Set<string>;
        try {
            running = new Set((await listRunningGames()).map(path => path.toLowerCase()));
        } catch {
            return; // The next check will try again.
        }

        // A game was started or stopped in the meantime: this answer is outdated.
        if (changes !== changesBefore) return;

        for (const game of gameList.value) {
            for (const executable of supportedExecutables(game)) {
                const isRunning = running.has(simulationPath(game, executable));
                if (isRunning === (executable.is_running ?? false)) continue;

                // The window counts whole seconds, hence the small tolerance.
                const isTimeUp = (executable.stops_at ?? Infinity) <= Date.now() + 2000;
                markRunning(game.id, executable.name, isRunning);

                if (isRunning) addLog(t.value.events.stillRunning(game.name));
                else if (isTimeUp) addLog(t.value.events.timeUp(game.name));
                else addLog(t.value.events.windowClosed(game.name));
            }
        }
    }

    // While a game is running: a countdown every second, a check every few seconds.
    let ticks = 0;
    let ticker: number | undefined;
    watch(isAnyRunning, running => {
        window.clearInterval(ticker);
        if (!running) return;
        ticker = window.setInterval(() => {
            now.value = Date.now();
            const isTimeUp = gameList.value.some(game => gameRemainingMs(game) === 0);
            if (isTimeUp || ++ticks % CHECK_EVERY === 0) refresh();
        }, 1000);
    });

    // A simulation may still be open from the last time the application was used:
    // checked at startup, then whenever a game is added to the list.
    watch(() => gameList.value.length, refresh, { immediate: true });

    /* -------------------------------------------------------------- */
    /* Actions of the Home page                                        */
    /* -------------------------------------------------------------- */

    /** Runs `action` while the button of the executable is disabled. */
    async function whileBusy(game: Game, executable: GameExecutable, action: () => Promise<void>) {
        const item = game.executables.find(exe => exe.name === executable.name);
        if (!item || item.is_busy) return;
        item.is_busy = true;
        try {
            await action();
        } finally {
            item.is_busy = false;
        }
    }

    /** Creates the simulation file, then opens the simulation window. */
    function start(game: Game, executable: GameExecutable) {
        return whileBusy(game, executable, async () => {
            try {
                await createFakeGame(game, executable);
                addLog(t.value.events.gameCreated(game.name));
            } catch (error) {
                addLog('error', t.value.events.createFailedWith(formatError(error)));
                return;
            }

            const minutes = autoStopEnabled.value ? autoStopMinutes.value : 0;
            try {
                addLog(t.value.events.starting(game.name, executable.name));
                await startFakeGame(game, executable, minutes ? minutes * 60 : undefined);
                markRunning(game.id, executable.name, true, minutes ? Date.now() + minutes * 60_000 : undefined);
                if (minutes) addLog(t.value.events.willStop(game.name, minutes));
            } catch (error) {
                addLog('error', t.value.events.startFailed(formatError(error)));
            }
        });
    }

    /** Closes the simulation window. */
    function stop(game: Game, executable: GameExecutable) {
        return whileBusy(game, executable, async () => {
            try {
                await stopFakeGame(game, executable);
                markRunning(game.id, executable.name, false);
                addLog(t.value.events.stopped(game.name, executable.name));
            } catch (error) {
                addLog('error', t.value.events.stopFailed(formatError(error)));
            }
        });
    }

    return {
        autoStopEnabled,
        autoStopMinutes,
        remainingMs,
        gameRemainingMs,
        isSimulated,
        markRunning,
        start,
        stop,
    };
});
