<script setup lang="ts">
import { computed, shallowRef, ref, useTemplateRef } from 'vue';
import { onClickOutside, refDebounced } from '@vueuse/core';
import { useFuse, UseFuseOptions } from '@vueuse/integrations/useFuse';
import Fuse from 'fuse.js';
import type { Game } from '@/types/types';
import IconSearch from './IconSearch.vue';
import IconRefresh from './IconRefresh.vue';
import IconPlus from './IconPlus.vue';
import IconSpinner from './IconSpinner.vue';
import IconVerified from './IconVerified.vue';

const props = defineProps<{
    /** Catalogue complet des jeux détectables par Discord. */
    games: Game[];
    /** Identifiants des jeux déjà présents dans la liste de l'utilisateur. */
    addedIds: string[];
    isLoading: boolean;
}>();

const emit = defineEmits<{
    add: [game: Game];
    refresh: [];
}>();

const searchQuery = shallowRef('');
const debouncedSearchQuery = refDebounced(searchQuery, 250);
const isOpen = ref(false);

const containerRef = useTemplateRef<HTMLElement>('containerRef');
onClickOutside(containerRef, () => { isOpen.value = false; });

// Certains titres contiennent ©, ™ ou ® : on les ignore pour ne pas gêner la recherche.
const IGNORED_SYMBOLS_REGEX = /[\u00A9\u2122\u00AE]/g;

const fuseOptions = computed<UseFuseOptions<Game>>(() => ({
    fuseOptions: {
        // Le nom prime, puis les alias, et enfin les exécutables.
        keys: [
            { name: 'name', weight: 0.7 },
            { name: 'aliases', weight: 0.2 },
            { name: 'executables.name', weight: 0.1 },
        ],
        getFn: (obj: any, path: string[] | string) => {
            const value = Fuse.config.getFn(obj, path);
            return typeof value === 'string' ? value.replace(IGNORED_SYMBOLS_REGEX, '') : value;
        },
        isCaseSensitive: false,
        // 0 = correspondance parfaite, 1 = aucune correspondance.
        threshold: 0.5,
        includeScore: true,
        includeMatches: false,
    },
    resultLimit: 12,
    matchAllWhenSearchEmpty: false,
}));

const { results: searchResults } = useFuse(debouncedSearchQuery, () => props.games, fuseOptions);

const hasQuery = computed(() => debouncedSearchQuery.value.trim().length > 0);

function isAlreadyAdded(game: Game) {
    return props.addedIds.includes(game.id);
}

function addGame(game: Game) {
    if (isAlreadyAdded(game)) return;
    emit('add', game);
    isOpen.value = false;
    searchQuery.value = '';
}

/** Aperçu court des exécutables surveillés par Discord. */
function executablePreview(game: Game) {
    return game.executables
        .slice(0, 3)
        .map(exe => exe.name.split(/[\/]/).pop())
        .join(' · ');
}
</script>

<template>
    <div ref="containerRef" class="relative">
        <div class="flex gap-2">
            <div class="relative flex-1">
                <IconSearch class="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-subtle" />
                <input
                    v-model="searchQuery"
                    type="search"
                    class="input pl-9"
                    placeholder="Rechercher un jeu vérifié par Discord…"
                    @focus="isOpen = true"
                />
            </div>

            <button
                class="btn btn-secondary"
                :disabled="isLoading"
                title="Récupérer la liste des jeux la plus récente"
                @click="emit('refresh')"
            >
                <IconSpinner v-if="isLoading" class="h-4 w-4" />
                <IconRefresh v-else class="h-4 w-4" />
                <span class="hidden sm:inline">Actualiser</span>
            </button>
        </div>

        <!-- Résultats de recherche -->
        <Transition
            enter-active-class="transition duration-150 ease-out"
            enter-from-class="opacity-0 -translate-y-1"
            leave-active-class="transition duration-100 ease-in"
            leave-to-class="opacity-0"
        >
            <div
                v-if="isOpen"
                class="card absolute z-40 mt-2 max-h-[22rem] w-full overflow-y-auto p-1"
            >
                <template v-if="searchResults.length > 0">
                    <button
                        v-for="result in searchResults"
                        :key="result.item.id"
                        class="group flex w-full items-center gap-3 rounded-app px-3 py-2.5 text-left transition-colors hover:bg-panel-hover disabled:opacity-50 disabled:hover:bg-transparent"
                        :disabled="isAlreadyAdded(result.item)"
                        @click="addGame(result.item)"
                    >
                        <div class="min-w-0 flex-1">
                            <div class="flex items-center gap-1.5">
                                <span class="truncate text-sm font-medium text-fg">{{ result.item.name }}</span>
                                <IconVerified class="h-4 w-4 shrink-0 text-brand" />
                            </div>
                            <div class="mono mt-0.5 truncate text-subtle">
                                {{ executablePreview(result.item) }}
                            </div>
                        </div>

                        <span v-if="isAlreadyAdded(result.item)" class="pill pill-success shrink-0">Ajouté</span>
                        <span v-else class="pill pill-brand shrink-0">
                            <IconPlus class="h-3.5 w-3.5" />
                            Ajouter
                        </span>
                    </button>
                </template>

                <p v-else-if="hasQuery" class="px-3 py-6 text-center text-sm text-muted">
                    Aucun jeu ne correspond à « {{ debouncedSearchQuery }} ».
                </p>

                <p v-else class="px-3 py-6 text-center text-sm text-muted">
                    Saisissez le nom d'un jeu pour l'ajouter à votre liste.
                </p>
            </div>
        </Transition>
    </div>
</template>
