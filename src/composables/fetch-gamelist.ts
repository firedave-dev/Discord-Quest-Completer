import { Game } from '@/types/types';
import { createGlobalState, tryOnMounted, useAsyncState } from '@vueuse/core';
import { ref } from 'vue';
import { message } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';
import { useGlobalState } from './app-state';

/**
 * Récupère la liste des jeux détectables par Discord.
 *
 * Trois sources sont utilisées, dans cet ordre :
 *   1. le miroir GitHub Pages (rapide et stable) ;
 *   2. l'API Discord ;
 *   3. la copie embarquée dans l'application (secours hors ligne).
 *
 * État global : le catalogue n'est récupéré qu'une fois et reste partagé entre
 * l'accueil et la rotation automatique.
 */
export const useFetchGameList = createGlobalState(() => {
    const { addLog } = useGlobalState();

    async function fetchGameListGHMirror() {
        addLog('Récupération de la liste des jeux depuis le miroir GitHub…');
        const response = await invoke('fetch_gamelist_gh_mirror');
        return response as Game[] | unknown[] | undefined;
    }

    async function fetchGameListFromDiscord() {
        addLog('Récupération de la liste des jeux directement depuis Discord…');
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
        addLog('Chargement de la liste embarquée (secours)…');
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
            addLog('error', 'Impossible de lancer la récupération (miroir GitHub ou liste embarquée).');
        }

        if (errorGH.value) {
            fetchError.value = 'Le miroir GitHub est injoignable.';
            addLog('error', 'Échec de la récupération depuis le miroir GitHub.');

            await executeDiscord();
            if (errorDiscord.value) {
                fetchError.value = 'Discord et le miroir GitHub sont injoignables.';
                addLog('error', 'Échec de la récupération depuis Discord.');
            }
        }

        // La liste embarquée est le dernier recours : on se contente de tracer l'erreur.
        if (errorBundled.value) {
            addLog('error', 'Échec du chargement de la liste embarquée.');
        }

        if (fetchError.value) {
            await message(
                `${fetchError.value}\n\nLa dernière liste connue est utilisée à la place.`,
                {
                    title: 'Mise à jour de la liste des jeux',
                    kind: 'error',
                    buttons: { ok: 'OK' },
                }
            );
        }

        if (gameListGHMirror.value && gameListGHMirror.value?.length > 0 && isValidGameList(gameListGHMirror.value)) {
            gameDB.value = gameListGHMirror.value as Game[] || [];
            addLog(`Liste du miroir GitHub utilisée (${gameListGHMirror.value.length} entrées).`);
        } else if (gameListFromDiscord.value && gameListFromDiscord.value?.length > 0 && isValidGameList(gameListFromDiscord.value)) {
            gameDB.value = gameListFromDiscord.value as Game[] || [];
            addLog(`Liste de Discord utilisée (${gameListFromDiscord.value.length} entrées).`);
        } else {
            // La liste embarquée est toujours disponible.
            gameDB.value = bundledGameList.value;
            addLog(`Liste embarquée utilisée (${bundledGameList.value.length} entrées).`);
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
