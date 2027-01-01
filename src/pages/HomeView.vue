<script setup lang="ts">
import { computed, ref } from 'vue';
import type { Game } from '@/types/types';
import { useFetchGameList } from '@/composables/fetch-gamelist';
import { useGameLibrary } from '@/composables/game-library';
import { useRichPresence } from '@/composables/rich-presence';
import { AUTO_STOP_LIMITS, useSimulations } from '@/composables/simulations';
import { useI18n } from '@/i18n';
import { formatCountdown } from '@/utils/duration';
import GameSearch from '@/components/GameSearch.vue';
import GameArt from '@/components/GameArt.vue';
import GameExecutables from '@/components/GameExecutables.vue';
import AppDialog from '@/components/AppDialog.vue';
import NumberField from '@/components/NumberField.vue';
import IconVerified from '@/components/IconVerified.vue';
import IconGamepad from '@/components/IconGamepad.vue';
import IconTrash from '@/components/IconTrash.vue';
import IconSpinner from '@/components/IconSpinner.vue';

const { t, locale } = useI18n();
const { gameDB, isFetching, fetchGameList } = useFetchGameList();

const {
    gameList,
    selectedGame,
    addedGameIds,
    addGameToList,
    removeGameFromList,
    selectGame,
} = useGameLibrary();

const { autoStopEnabled, autoStopMinutes, gameRemainingMs, isSimulated } = useSimulations();
const richPresence = useRichPresence();

/** A game is active when it is simulated, or displayed through Rich Presence. */
function isActive(game: Game) {
    return isSimulated(game)
        || (richPresence.status.value === 'connected' && richPresence.game.value?.id === game.id);
}

const activeGame = computed(() => gameList.value.find(isActive) ?? null);

/* ------------------------------------------------------------------ */
/* Rich Presence (experimental)                                        */
/* ------------------------------------------------------------------ */
const showAdvanced = ref(false);
const isWarningOpen = ref(false);

function toggleRichPresence() {
    if (richPresence.status.value === 'connected') {
        richPresence.disconnect();
    } else {
        isWarningOpen.value = true;
    }
}

function connectAnyway() {
    isWarningOpen.value = false;
    if (selectedGame.value) richPresence.connect(selectedGame.value);
}
</script>

<template>
    <div class="mx-auto max-w-6xl px-5 py-6">
        <!-- Search -->
        <GameSearch
            :games="gameDB"
            :added-ids="addedGameIds"
            :is-loading="isFetching"
            @add="addGameToList"
            @refresh="fetchGameList()"
        />

        <p class="mt-2 flex items-center gap-1.5 px-1 text-xs text-subtle">
            <IconSpinner v-if="isFetching" class="h-3 w-3" />
            <span v-if="isFetching">{{ t.home.updatingCatalogue }}</span>
            <span v-else>{{ t.home.gamesAvailable(gameDB.length.toLocaleString(locale)) }}</span>
        </p>

        <div class="mt-5 grid items-start gap-5 lg:grid-cols-[20rem_minmax(0,1fr)]">
            <!-- Left column: my list -->
            <section class="card overflow-hidden">
                <div class="card-header">
                    <h2 class="card-title">{{ t.home.myList }}</h2>
                    <span class="pill pill-neutral">{{ gameList.length }}</span>
                </div>

                <div v-if="gameList.length === 0" class="px-4 py-10 text-center">
                    <IconGamepad class="mx-auto h-8 w-8 text-subtle" />
                    <p class="mt-3 text-sm text-muted">{{ t.home.emptyList }}</p>
                    <p class="mt-1 text-xs text-subtle">{{ t.home.emptyListHint }}</p>
                </div>

                <ul v-else class="max-h-[60vh] overflow-y-auto p-2">
                    <li v-for="game in gameList" :key="game.uid">
                        <div
                            class="group flex w-full cursor-pointer items-center gap-2 rounded-app border px-3 py-2.5 text-left transition-colors"
                            :class="selectedGame?.uid === game.uid
                                ? 'border-brand/60 bg-brand-soft'
                                : 'border-transparent hover:bg-panel-hover'"
                            @click="selectGame(game)"
                        >
                            <GameArt :game="game" class="h-9 w-9" />
                            <div class="min-w-0 flex-1">
                                <div class="flex items-center gap-1.5">
                                    <span class="truncate text-sm font-medium">{{ game.name }}</span>
                                    <IconVerified class="h-4 w-4 shrink-0 text-brand" />
                                </div>
                                <span v-if="isActive(game)" class="mt-1 inline-flex items-center gap-1.5 text-xs text-success">
                                    <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                                    {{ t.home.running }}
                                    <span v-if="gameRemainingMs(game) !== null" class="tabular-nums">
                                        · {{ formatCountdown(gameRemainingMs(game) ?? 0) }}
                                    </span>
                                </span>
                            </div>

                            <button
                                v-if="!isActive(game)"
                                class="btn btn-ghost btn-icon h-7 w-7 opacity-0 transition-opacity group-hover:opacity-100 hover:text-danger"
                                :title="t.home.removeFromList"
                                @click.stop="removeGameFromList(game)"
                            >
                                <IconTrash class="h-4 w-4" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>

            <!-- Right column: selected game -->
            <section class="card overflow-hidden">
                <template v-if="selectedGame">
                    <div class="card-header">
                        <GameArt :game="selectedGame" :resolution="256" class="h-20 w-20 rounded-app text-2xl" />
                        <div class="min-w-0 flex-1">
                            <h2 class="truncate text-base font-semibold">{{ selectedGame.name }}</h2>
                            <p class="mono mt-0.5 text-subtle">ID {{ selectedGame.id }}</p>
                        </div>
                        <span v-if="isActive(selectedGame)" class="pill pill-success shrink-0">
                            <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                            {{ t.home.running }}
                        </span>
                        <span v-else class="pill pill-neutral shrink-0">{{ t.home.stopped }}</span>
                    </div>

                    <div class="space-y-5 p-4">
                        <!-- Automatic stop -->
                        <fieldset
                            :disabled="isSimulated(selectedGame)"
                            class="rounded-app border border-line bg-panel-soft px-3 py-2.5 transition-opacity disabled:opacity-60"
                        >
                            <div class="flex flex-wrap items-center gap-2 text-sm font-medium">
                                <label class="flex cursor-pointer items-center gap-2.5">
                                    <input v-model="autoStopEnabled" type="checkbox" class="h-4 w-4 accent-brand" />
                                    {{ t.home.autoStop }}
                                </label>
                                <NumberField
                                    v-model="autoStopMinutes"
                                    class="w-20"
                                    hide-label
                                    :label="t.home.autoStopMinutes"
                                    :min="AUTO_STOP_LIMITS.min"
                                    :max="AUTO_STOP_LIMITS.max"
                                />
                                <span>{{ t.home.minutes }}</span>
                            </div>
                            <p class="mt-1.5 text-xs text-subtle">{{ t.home.autoStopHint(AUTO_STOP_LIMITS.max) }}</p>
                        </fieldset>

                        <div>
                            <h3 class="mb-2 text-xs font-semibold tracking-wider text-subtle uppercase">
                                {{ t.home.executables }}
                            </h3>
                            <GameExecutables :game="selectedGame" />
                        </div>

                        <div v-if="selectedGame.aliases?.length">
                            <h3 class="mb-2 text-xs font-semibold tracking-wider text-subtle uppercase">
                                {{ t.home.otherNames }}
                            </h3>
                            <div class="flex flex-wrap gap-1.5">
                                <span v-for="alias in selectedGame.aliases" :key="alias" class="pill pill-neutral mono">
                                    {{ alias }}
                                </span>
                            </div>
                        </div>

                        <!-- Advanced options -->
                        <div class="border-t border-line pt-4">
                            <button
                                class="flex w-full items-center justify-between text-xs font-semibold tracking-wider text-subtle uppercase transition-colors hover:text-fg"
                                @click="showAdvanced = !showAdvanced"
                            >
                                {{ t.home.advanced }}
                                <span class="text-base leading-none">{{ showAdvanced ? '−' : '+' }}</span>
                            </button>

                            <div v-if="showAdvanced" class="mt-3 rounded-app border border-line bg-panel-soft p-3">
                                <p class="text-sm font-medium">{{ t.richPresence.title }}</p>
                                <p class="mt-1 text-xs text-muted">
                                    {{ t.richPresence.hint }}
                                </p>
                                <button
                                    class="btn mt-3 w-full"
                                    :class="richPresence.status.value === 'connected' ? 'btn-danger' : 'btn-secondary'"
                                    :disabled="richPresence.status.value === 'connecting'"
                                    @click="toggleRichPresence"
                                >
                                    <IconSpinner v-if="richPresence.status.value === 'connecting'" class="h-4 w-4" />
                                    {{ t.richPresence.button[richPresence.status.value] }}
                                </button>
                                <p v-if="richPresence.error.value" class="mt-2 rounded-app bg-danger-soft px-3 py-2 text-xs text-danger">
                                    {{ richPresence.error.value }}
                                </p>
                                <p v-else-if="richPresence.status.value === 'connected'" class="mt-2 text-xs text-success">
                                    {{ t.richPresence.connectedFor(richPresence.game.value?.name ?? '') }}
                                </p>
                            </div>
                        </div>
                    </div>
                </template>

                <!-- No game selected: getting started -->
                <div v-else class="px-6 py-12">
                    <div class="mx-auto max-w-sm text-center">
                        <IconGamepad class="mx-auto h-10 w-10 text-subtle" />
                        <h2 class="mt-4 text-base font-semibold">{{ t.home.noGameSelected }}</h2>
                        <p class="mt-1 text-sm text-muted">{{ t.home.noGameSelectedHint }}</p>
                    </div>

                    <ol class="mx-auto mt-6 max-w-sm space-y-3">
                        <li
                            v-for="(step, index) in t.home.steps"
                            :key="index"
                            class="flex gap-3"
                        >
                            <span class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-brand-soft text-xs font-semibold text-brand">
                                {{ index + 1 }}
                            </span>
                            <span class="text-sm text-muted">{{ step }}</span>
                        </li>
                    </ol>
                </div>

                <!-- What Discord is showing -->
                <div class="border-t border-line bg-panel-soft px-4 py-3">
                    <p v-if="activeGame" class="flex items-center gap-2 text-xs text-muted">
                        <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                        <span>
                            {{ t.home.statusBefore }}
                            <strong class="font-medium text-fg">{{ activeGame.name }}</strong>
                            {{ t.home.statusAfter }}
                        </span>
                    </p>
                    <p v-else class="text-xs text-subtle">
                        {{ t.home.statusIdle }}
                    </p>
                </div>
            </section>
        </div>

        <!-- Rich Presence warning -->
        <AppDialog :open="isWarningOpen" :title="t.dialogs.experimentalTitle" @close="isWarningOpen = false">
            <p>{{ t.dialogs.experimentalBody }}</p>
            <p>{{ t.dialogs.experimentalRisk }}</p>
            <template #actions>
                <button class="btn btn-secondary" @click="isWarningOpen = false">{{ t.dialogs.cancel }}</button>
                <button class="btn btn-primary" @click="connectAnyway">{{ t.dialogs.continueAnyway }}</button>
            </template>
        </AppDialog>
    </div>
</template>
