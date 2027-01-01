import { createGlobalState } from '@vueuse/core';
import { computed, ref, watch } from 'vue';
import { randomString } from '@/utils/random-string';
import type { Game } from '@/types/types';
import { useI18n } from '@/i18n';
import { useGlobalState } from './app-state';

const STORAGE_KEY = 'dqc:my-list';

/** What is kept between two launches. */
interface SavedList {
    games: Game[];
    selectedId: string | null;
}

/**
 * Copies the description of a game, without its current state (running or not).
 *
 * The copy also keeps "My list" separate from the catalogue it comes from.
 */
function describe({ id, name, aliases, executables, icon_hash, cover_image_hash }: Game): Game {
    return {
        id,
        name,
        aliases,
        executables: executables.map(({ name, os, is_launcher }) => ({ name, os, is_launcher })),
        icon_hash,
        cover_image_hash,
    };
}

function isUsable(game: Partial<Game> | null): game is Game {
    return typeof game?.id === 'string'
        && typeof game.name === 'string'
        && Array.isArray(game.executables)
        && game.executables.every(executable => typeof executable?.name === 'string');
}

/** Reads the saved list. Anything missing or damaged is ignored. */
function loadList(): SavedList {
    try {
        const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}');
        return {
            games: Array.isArray(saved.games) ? saved.games.filter(isUsable).map(describe) : [],
            selectedId: saved.selectedId ?? null,
        };
    } catch {
        return { games: [], selectedId: null };
    }
}

/**
 * "My list": the games the user added from the search bar.
 *
 * The list is shared by the Home and Rotation pages, and remembered between two
 * launches of the application.
 */
export const useGameLibrary = createGlobalState(() => {
    const { addLog } = useGlobalState();
    const { t } = useI18n();

    const saved = loadList();
    const gameList = ref<Game[]>(saved.games.map(game => ({ uid: randomString(), ...game })));
    const selectedGameId = ref<string | null | undefined>(
        gameList.value.find(game => game.id === saved.selectedId)?.uid,
    );

    const selectedGame = computed(() => {
        if (!selectedGameId.value) return null;
        return gameList.value.find(g => g.uid === selectedGameId.value) ?? null;
    });

    const addedGameIds = computed(() => gameList.value.map(g => g.id));

    // `flush: 'post'` groups the changes made at the same time into a single save.
    watch([gameList, selectedGame], () => {
        const list: SavedList = {
            games: gameList.value.map(describe),
            selectedId: selectedGame.value?.id ?? null,
        };
        localStorage.setItem(STORAGE_KEY, JSON.stringify(list));
    }, { deep: true, flush: 'post' });

    /** Adds a game to the list, unless it is already there, and selects it. */
    function addGameToList(game: Game) {
        if (!gameList.value.some(g => g.id === game.id)) {
            const entry: Game = { uid: randomString(), ...describe(game) };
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

    /**
     * Updates the games of the list with the latest catalogue: Discord sometimes
     * changes the executables or the artwork of a game.
     *
     * A running game is left untouched, because its executable is needed to stop it.
     */
    function refreshFromCatalogue(catalogue: Game[]) {
        const wanted = new Map(gameList.value.map(game => [game.id, game]));
        for (const latest of catalogue) {
            const game = wanted.get(latest.id);
            if (game && isUsable(latest) && !game.executables.some(exe => exe.is_running)) {
                Object.assign(game, describe(latest));
            }
        }
    }

    return {
        gameList,
        selectedGameId,
        selectedGame,
        addedGameIds,
        addGameToList,
        removeGameFromList,
        selectGame,
        refreshFromCatalogue,
    };
});
