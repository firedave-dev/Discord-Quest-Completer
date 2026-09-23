import { createGlobalState } from '@vueuse/core';
import { computed, ref } from 'vue';
import { randomString } from '@/utils/random-string';
import type { Game } from '@/types/types';
import { useGlobalState } from './app-state';

/**
 * « Ma liste » : les jeux que l'utilisateur a ajoutés depuis la recherche.
 *
 * État global car l'accueil et la rotation automatique manipulent les mêmes
 * objets : quand la rotation lance un jeu de la liste, l'accueil le montre
 * immédiatement comme « en cours ».
 */
export const useGameLibrary = createGlobalState(() => {
    const { addLog } = useGlobalState();

    const gameList = ref<Game[]>([]);
    const selectedGameId = ref<string | null | undefined>(null);

    const selectedGame = computed(() => {
        if (!selectedGameId.value) return null;
        return gameList.value.find(g => g.uid === selectedGameId.value) ?? null;
    });

    const addedGameIds = computed(() => gameList.value.map(g => g.id));

    const runningGame = computed(() => gameList.value.find(g => g.is_running) ?? null);

    function addGameToList(game: Game) {
        if (!gameList.value.some(g => g.id === game.id)) {
            const entry: Game = { uid: randomString(), ...game };
            gameList.value.push(entry);
            // Le jeu tout juste ajoute devient le jeu actif : une etape de moins.
            selectedGameId.value = entry.uid;
            addLog(`Jeu ajouté à la liste : ${game.name}`);
        }
    }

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
