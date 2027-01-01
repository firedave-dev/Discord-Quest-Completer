import { Game } from '@/types/types';
import { createGlobalState, tryOnMounted, useAsyncState } from '@vueuse/core';
import { ref } from 'vue';
import { message } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from '@/i18n';
import { useGlobalState } from './app-state';

/**
 * List of the games Discord can detect.
 *
 * Three sources are tried, in this order:
 *   1. the GitHub mirror;
 *   2. the Discord API;
 *   3. the copy shipped with the application.
 *
 * The list is downloaded once and shared by the Home and Rotation pages.
 */
export const useFetchGameList = createGlobalState(() => {
    const { addLog } = useGlobalState();
    const { t } = useI18n();

    async function fetchGameListGHMirror() {
        addLog(t.value.events.fetchingMirror);
        const response = await invoke('fetch_gamelist_gh_mirror');
        return response as Game[] | unknown[] | undefined;
    }

    async function fetchGameListFromDiscord() {
        addLog(t.value.events.fetchingDiscord);
        const response = await invoke('fetch_gamelist_from_discord');
        return response as Game[] | unknown[] | undefined;
    }

    const {
        state: gameListGHMirror,
        error: errorGH,
        isReady: isReadyGH,
        execute: executeGH,
        isLoading: isLoadingGH
    } = useAsyncState<Game[] | unknown[] | undefined>(fetchGameListGHMirror, [], {
        immediate: false,
        resetOnExecute: true,
    });

    const {
        state: gameListFromDiscord,
        error: errorDiscord,
        isReady: isReadyDiscord,
        execute: executeDiscord,
        isLoading: isLoadingDiscord
    } = useAsyncState(fetchGameListFromDiscord, [], {
        immediate: false,
        resetOnExecute: true,
    });

    const {
        state: bundledGameList,
        error: errorBundled,
        isReady: isReadyBundled,
        execute: executeBundled,
        isLoading: isLoadingBundled
    } = useAsyncState(() => {
        addLog(t.value.events.loadingBundled);
        return import('../assets/gamelist.json').then(res => res.default);
    }, [], {
        immediate: false,
        resetOnExecute: true,
    });

    const fetchError = ref<string | null>(null);

    const gameDB = ref<Game[]>([]);

    const allFetchDone = ref(false);

    function isValidGameList(data: any): boolean {
        return Array.isArray(data) && data[0] && 'aliases' in data[0] && 'name' in data[0] && 'executables' in data[0];
    }

    async function fetchGameList() {
        allFetchDone.value = false;
        fetchError.value = null;

        try {
            await Promise.all([executeGH(), executeBundled()]);
        } catch {
            addLog('error', t.value.events.fetchNotStarted);
        }

        if (errorGH.value) {
            fetchError.value = t.value.updateAlert.mirrorDown;
            addLog('error', t.value.events.mirrorFailed);

            await executeDiscord();
            if (errorDiscord.value) {
                fetchError.value = t.value.updateAlert.allDown;
                addLog('error', t.value.events.discordFailed);
            }
        }

        if (errorBundled.value) {
            addLog('error', t.value.events.bundledFailed);
        }

        if (fetchError.value) {
            await message(
                `${fetchError.value}\n\n${t.value.updateAlert.fallback}`,
                {
                    title: t.value.updateAlert.title,
                    kind: 'error',
                    buttons: { ok: 'OK' },
                }
            );
        }

        if (gameListGHMirror.value && gameListGHMirror.value?.length > 0 && isValidGameList(gameListGHMirror.value)) {
            gameDB.value = gameListGHMirror.value as Game[] || [];
            addLog(t.value.events.usingMirror(gameListGHMirror.value.length));
        } else if (gameListFromDiscord.value && gameListFromDiscord.value?.length > 0 && isValidGameList(gameListFromDiscord.value)) {
            gameDB.value = gameListFromDiscord.value as Game[] || [];
            addLog(t.value.events.usingDiscord(gameListFromDiscord.value.length));
        } else {
            gameDB.value = bundledGameList.value;
            addLog(t.value.events.usingBundled(bundledGameList.value.length));
        }

        allFetchDone.value = true;
    }

    tryOnMounted(async () => {
        await fetchGameList();
    });

    return {
        gameListGHMirror,
        gameListFromDiscord,
        bundledGameList,
        fetchError,
        isReadyGH,
        isReadyDiscord,
        isReadyBundled,
        gameDB,
        fetchGameList,
        isLoadingGH,
        isLoadingDiscord,
        isLoadingBundled,
        allFetchDone
    }
});
