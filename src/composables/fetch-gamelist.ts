import type { Game } from '@/types/types';
import { createGlobalState, tryOnMounted } from '@vueuse/core';
import { ref, shallowRef } from 'vue';
import { message } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from '@/i18n';
import { useGlobalState } from './app-state';
import { useGameLibrary } from './game-library';
import { formatError } from './game-runner';

/** Checks that an answer really is a list of games. */
function isGameList(data: unknown): data is Game[] {
    if (!Array.isArray(data) || data.length === 0) return false;
    const first = data[0];
    return first && 'name' in first && 'aliases' in first && 'executables' in first;
}

/**
 * List of the games Discord can detect.
 *
 * The copy shipped with the application is displayed first, so the search works
 * right away, even without an internet connection. It is then replaced by the
 * latest list, taken from the GitHub mirror or, failing that, from Discord.
 *
 * The list is downloaded once and shared by the Home and Rotation pages.
 */
export const useFetchGameList = createGlobalState(() => {
    const { addLog } = useGlobalState();
    const { refreshFromCatalogue } = useGameLibrary();
    const { t } = useI18n();

    const gameDB = shallowRef<Game[]>([]);
    const isFetching = ref(false);

    async function loadBundledList() {
        addLog(t.value.events.loadingBundled);
        try {
            const { default: games } = await import('../assets/gamelist.json');
            gameDB.value = games as Game[];
            addLog(t.value.events.usingBundled(games.length));
        } catch {
            addLog('error', t.value.events.bundledFailed);
        }
    }

    /** Runs a command of the Rust side that downloads the list. Fails if it is not usable. */
    async function download(command: string) {
        const games = await invoke(command);
        if (!isGameList(games)) throw new Error('unexpected answer');
        return games;
    }

    async function downloadLatestList(): Promise<Game[] | null> {
        addLog(t.value.events.fetchingMirror);
        try {
            const games = await download('fetch_gamelist_gh_mirror');
            addLog(t.value.events.usingMirror(games.length));
            return games;
        } catch (error) {
            addLog('warning', t.value.events.mirrorFailed(formatError(error)));
        }

        addLog(t.value.events.fetchingDiscord);
        try {
            const games = await download('fetch_gamelist_from_discord');
            addLog(t.value.events.usingDiscord(games.length));
            return games;
        } catch (error) {
            addLog('error', t.value.events.discordFailed(formatError(error)));
        }

        return null;
    }

    async function fetchGameList() {
        if (isFetching.value) return;
        isFetching.value = true;

        if (gameDB.value.length === 0) await loadBundledList();
        const latest = await downloadLatestList();
        if (latest) {
            gameDB.value = latest;
            refreshFromCatalogue(latest);
        }

        isFetching.value = false;

        if (!latest) {
            await message(t.value.updateAlert.body, {
                title: t.value.updateAlert.title,
                kind: 'warning',
                buttons: { ok: 'OK' },
            });
        }
    }

    tryOnMounted(fetchGameList);

    return { gameDB, isFetching, fetchGameList };
});
