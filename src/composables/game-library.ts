import { createGlobalState } from '@vueuse/core';
import { computed, ref } from 'vue';
import { randomString } from '@/utils/random-string';
import type { Game } from '@/types/types';
import { useI18n } from '@/i18n';
import { useGlobalState } from './app-state';

/**
 * "My list": the games the user added from the search bar.
 *
 * The list is shared by the Home and Rotation pages. A game started by the
 * rotation therefore also appears as running on the Home page.
 */
export const useGameLibrary = createGlobalState(() => {
    const { addLog } = useGlobalState();
    const { t } = useI18n();

    const gameList = ref<Game[]>([]);
    const selectedGameId = ref<string | null | undefined>(null);

    const selectedGame = computed(() => {
        if (!selectedGameId.value) return null;
        return gameList.value.find(g => g.uid === selectedGameId.value) ?? null;
    });

    const addedGameIds = computed(() => gameList.value.map(g => g.id));

    const runningGame = computed(() => gameList.value.find(g => g.is_running) ?? null);

    /** Adds a game to the list, unless it is already there, and selects it. */
    function addGameToList(game: Game) {
        if (!gameList.value.some(g => g.id === game.id)) {
            const entry: Game = { uid: randomString(), ...game };
            gameList.value.push(entry);
            selectedGameId.value = entry.uid;
            addLog(t.value.events.gameAdded(game.name));
        }
    }

    /** Removes a game. If it was selected, the first game of the list replaces it. */
    function removeGameFromList(game: Game) {
        const gameId = game.uid;
        gameList.value = gameList.value.filter(g => g.uid !== gameId);
        if (selectedGameId.value === gameId) {
            selectedGameId.value = gameList.value[0]?.uid ?? null;
        }
    }

    function selectGame(game: Game) {
        selectedGameId.value = game?.uid;
    }

    return {
        gameList,
        selectedGameId,
        selectedGame,
        addedGameIds,
        runningGame,
        addGameToList,
        removeGameFromList,
        selectGame,
    };
});
