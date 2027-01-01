<script setup lang="ts">
import { ref, computed, provide } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { emit as emitTauriEvent } from '@tauri-apps/api/event';
import { GameActionsProvider, GameExecutable, type Game } from '@/types/types';
import { GameActionsKey } from '@/constants/constants';
import { useFetchGameList } from '@/composables/fetch-gamelist';
import { useGameLibrary } from '@/composables/game-library';
import { createFakeGame, formatError, startFakeGame, stopFakeGame } from '@/composables/game-runner';
import { useGlobalState } from '@/composables/app-state';
import { useI18n } from '@/i18n';
import GameSearch from '@/components/GameSearch.vue';
import GameArt from '@/components/GameArt.vue';
import GameExecutables from '@/components/GameExecutables.vue';
import AppDialog from '@/components/AppDialog.vue';
import IconVerified from '@/components/IconVerified.vue';
import IconGamepad from '@/components/IconGamepad.vue';
import IconTrash from '@/components/IconTrash.vue';
import IconSpinner from '@/components/IconSpinner.vue';

type DialogKey = 'none' | 'rpc_message_1' | 'no_game_selected';

const {
    gameDB,
    isLoadingBundled,
    isLoadingDiscord,
    isLoadingGH,
    fetchGameList,
} = useFetchGameList();

const { addLog } = useGlobalState();
const { t, locale } = useI18n();

const isFetching = computed(() => isLoadingGH.value || isLoadingDiscord.value || isLoadingBundled.value);

/* ------------------------------------------------------------------ */
/* Dialogs                                                             */
/* ------------------------------------------------------------------ */
const dialogKey = ref<DialogKey>('none');
const isDialogOpen = computed(() => dialogKey.value !== 'none');

function showDialog(key: DialogKey) {
    dialogKey.value = key;
}

function hideDialog() {
    dialogKey.value = 'none';
}

/* ------------------------------------------------------------------ */
/* My list                                                             */
/* ------------------------------------------------------------------ */
const {
    gameList,
    selectedGame,
    addedGameIds,
    runningGame,
    addGameToList,
    removeGameFromList,
    selectGame,
} = useGameLibrary();

const currentlyPlaying = ref<string | null>(null);

/* ------------------------------------------------------------------ */
/* State of a game and of its executables                              */
/* ------------------------------------------------------------------ */
function canPlayGame(game: Game | null) {
    if (!game) return false;
    return (game.is_installed && !game.is_running) ?? false;
}

function isGameInstalled(game: Game | null) {
    return game?.is_installed ?? false;
}

function isExecutableRunning(executable: GameExecutable) {
    return executable.is_running ?? false;
}

function isGameExecutableInstalled(executable: GameExecutable) {
    return executable.is_installed ?? false;
}

/* ------------------------------------------------------------------ */
/* Creating, starting and stopping a simulated game                    */
/* ------------------------------------------------------------------ */
async function createDummyGame(game: Game | null, executable: GameExecutable) {
    if (!game) return;

    const gameToInstall = gameList.value.find(g => g.uid === game.uid);
    const executableItem = gameToInstall?.executables.find(exe => exe.name === executable.name);

    if (gameToInstall && executableItem) {
        await createFakeGame(gameToInstall, executable);
        addLog(t.value.events.gameCreated(gameToInstall.name));
        gameToInstall.is_installed = true;
        executableItem.is_installed = true;
        return true;
    }
}

async function installAndPlay({ game, executable }: { game: Game, executable: GameExecutable }) {
    if (!game) return;

    try {
        const gameCreated = await createDummyGame(game, executable);
        if (gameCreated) {
            await playGame({ game, executable });
        } else {
            addLog('error', t.value.events.createFailed);
        }
    } catch (error) {
        addLog('error', t.value.events.createFailedWith(formatError(error)));
    }
}

async function playGame({ game, executable }: { game: Game, executable: GameExecutable }) {
    if (!game) return;

    try {
        addLog(t.value.events.starting(game.name, executable.name));
        currentlyPlaying.value = game.id;

        const gameToPlay = gameList.value.find(g => g.uid === game.uid);
        const executableItem = gameToPlay?.executables.find(exe => exe.name === executable.name);

        if (gameToPlay && executableItem) {
            await startFakeGame(gameToPlay, executable);
            gameToPlay.is_running = true;
            executableItem.is_running = true;
        }
    } catch (error) {
        currentlyPlaying.value = null;
        addLog('error', t.value.events.startFailed(formatError(error)));
    }
}

async function stopPlaying({ game, executable }: { game: Game, executable: GameExecutable }) {
    if (!game) return;

    currentlyPlaying.value = null;

    const gameToStop = gameList.value.find(g => g.uid === game.uid);
    const executableItem = gameToStop?.executables.find(exe => exe.name === executable.name);

    if (gameToStop && executableItem) {
        try {
            await stopFakeGame(executable);
            addLog(t.value.events.stopped(game.name, executable.name));
        } catch (error) {
            addLog('error', t.value.events.stopFailed(formatError(error)));
        } finally {
            // Stopping also fails when the user already closed the window: in
            // both cases, the game is no longer running.
            gameToStop.is_running = false;
            executableItem.is_running = false;
        }
    }
}

/* ------------------------------------------------------------------ */
/* Rich Presence (experimental)                                        */
/* ------------------------------------------------------------------ */
const isConnectedToRPC = ref(false);
const isConnecting = ref(false);
const showAdvanced = ref(false);

async function handleTestRPC(game: Game | null) {
    if (isConnectedToRPC.value || isConnecting.value) {
        emitTauriEvent('event_disconnect');
        addLog(t.value.events.rpcDisconnected);

        isConnectedToRPC.value = false;
        isConnecting.value = false;
        if (game) game.is_running = false;
        currentlyPlaying.value = null;
        return;
    }

    if (!game) {
        showDialog('no_game_selected');
        return;
    }

    showDialog('rpc_message_1');
}

async function continueRPCRisk(game: Game | null) {
    hideDialog();
    if (!game) return;

    const gameToTest = gameList.value.find(g => g.uid === game.uid);
    if (!gameToTest) return;

    isConnecting.value = true;
    addLog(t.value.events.rpcConnecting(gameToTest.name));

    try {
        await invoke('connect_to_discord_rpc_3', {
            activity_json: JSON.stringify({ app_id: gameToTest.id }),
            action: 'connect',
        });
        isConnectedToRPC.value = true;
        gameToTest.is_running = true;
        currentlyPlaying.value = gameToTest.id;
    } catch (error) {
        addLog('error', t.value.events.rpcFailed(formatError(error)));
    } finally {
        isConnecting.value = false;
    }
}

provide<GameActionsProvider>(GameActionsKey, {
    canPlayGame,
    isGameInstalled,
    isExecutableRunning,
    isGameExecutableInstalled,
});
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
                                <span v-if="game.is_running" class="mt-1 inline-flex items-center gap-1.5 text-xs text-success">
                                    <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                                    {{ t.home.running }}
                                </span>
                            </div>

                            <button
                                v-if="!game.is_running"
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
                        <span v-if="selectedGame.is_running" class="pill pill-success shrink-0">
                            <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                            {{ t.home.running }}
                        </span>
                        <span v-else class="pill pill-neutral shrink-0">{{ t.home.stopped }}</span>
                    </div>

                    <div class="space-y-5 p-4">
                        <div>
                            <h3 class="mb-2 text-xs font-semibold tracking-wider text-subtle uppercase">
                                {{ t.home.executables }}
                            </h3>
                            <GameExecutables
                                :game="selectedGame"
                                @play="playGame"
                                @stop="stopPlaying"
                                @install_and_play="installAndPlay"
                            />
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
                                <p class="text-sm font-medium">{{ t.home.richPresence }}</p>
                                <p class="mt-1 text-xs text-muted">
                                    {{ t.home.richPresenceHint }}
                                </p>
                                <button
                                    class="btn mt-3 w-full"
                                    :class="isConnecting || isConnectedToRPC ? 'btn-danger' : 'btn-secondary'"
                                    @click="handleTestRPC(selectedGame)"
                                >
                                    {{ isConnecting || isConnectedToRPC ? t.home.richPresenceDisconnect : t.home.richPresenceConnect }}
                                </button>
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
                    <p v-if="runningGame" class="flex items-center gap-2 text-xs text-muted">
                        <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                        <span>
                            {{ t.home.statusBefore }}
                            <strong class="font-medium text-fg">{{ runningGame.name }}</strong>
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
        <AppDialog
            :open="isDialogOpen && dialogKey === 'rpc_message_1'"
            :title="t.dialogs.experimentalTitle"
            @close="hideDialog"
        >
            <p>{{ t.dialogs.experimentalBody }}</p>
            <p>{{ t.dialogs.experimentalRisk }}</p>
            <template #actions>
                <button class="btn btn-secondary" @click="hideDialog">{{ t.dialogs.cancel }}</button>
                <button class="btn btn-primary" @click="continueRPCRisk(selectedGame)">{{ t.dialogs.continueAnyway }}</button>
            </template>
        </AppDialog>

        <!-- No game selected -->
        <AppDialog
            :open="isDialogOpen && dialogKey === 'no_game_selected'"
            :title="t.home.noGameSelected"
            @close="hideDialog"
        >
            <p>{{ t.dialogs.noGameSelectedBody }}</p>
            <template #actions>
                <button class="btn btn-primary" @click="hideDialog">{{ t.dialogs.understood }}</button>
            </template>
        </AppDialog>
    </div>
</template>
