<script setup lang="ts">
import { ref, computed, provide } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { emit as emitTauriEvent } from '@tauri-apps/api/event';
import { path } from '@tauri-apps/api';
import { randomString } from '@/utils/random-string';
import { GameActionsProvider, GameExecutable, type Game } from '@/types/types';
import { GameActionsKey } from '@/constants/constants';
import { useFetchGameList } from '@/composables/fetch-gamelist';
import { useGlobalState } from '@/composables/app-state';
import GameSearch from '@/components/GameSearch.vue';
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

const isFetching = computed(() => isLoadingGH.value || isLoadingDiscord.value || isLoadingBundled.value);

/** Guide affiché tant qu'aucun jeu n'est sélectionné. */
const startSteps = [
    'Recherchez un jeu vérifié par Discord et ajoutez-le à votre liste.',
    'Sélectionnez-le dans la colonne de gauche.',
    'Lancez un exécutable, puis laissez-le tourner le temps requis par la quête.',
];

/* ------------------------------------------------------------------ */
/* Boites de dialogue                                                  */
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
/* Liste des jeux selectionnes                                         */
/* ------------------------------------------------------------------ */
const gameList = ref<Game[]>([]);
const selectedGameId = ref<string | null | undefined>(null);
const currentlyPlaying = ref<string | null>(null);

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

/* ------------------------------------------------------------------ */
/* Etat d'un jeu / d'un executable                                     */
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
/* Actions : creation du faux jeu, lancement, arret                    */
/* ------------------------------------------------------------------ */
async function createDummyGame(game: Game | null, executable: GameExecutable) {
    if (!game) return;

    const gameToInstall = gameList.value.find(g => g.uid === game.uid);
    const executableItem = gameToInstall?.executables.find(exe => exe.name === executable.name);

    if (gameToInstall && executableItem) {
        await invoke('create_fake_game', {
            path: executable.path,
            executable_name: executable.filename,
            path_len: executable.segments,
            app_id: Number(gameToInstall.id),
        });
        addLog(`Faux exécutable créé pour : ${gameToInstall.name}`);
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
            addLog('error', 'Échec de la création du faux jeu.');
        }
    } catch (error) {
        addLog('error', `Échec de la création du faux jeu : ${formatError(error)}`);
    }
}

async function playGame({ game, executable }: { game: Game, executable: GameExecutable }) {
    if (!game) return;

    try {
        addLog(`Lancement de : ${game.name} (${executable.name})`);
        currentlyPlaying.value = game.id;

        const gameToPlay = gameList.value.find(g => g.uid === game.uid);
        const executableItem = gameToPlay?.executables.find(exe => exe.name === executable.name);

        if (gameToPlay && executableItem) {
            await invoke('run_background_process', {
                name: game.name,
                path: executable.path,
                executable_name: executable.filename,
                path_len: executable.segments,
                app_id: Number(gameToPlay.id),
                exec_path: path.join(executable.path!, executable.filename!),
            });
            gameToPlay.is_running = true;
            executableItem.is_running = true;
        }
    } catch (error) {
        currentlyPlaying.value = null;
        addLog('error', `Échec du lancement du jeu : ${formatError(error)}`);
    }
}

async function stopPlaying({ game, executable }: { game: Game, executable: GameExecutable }) {
    if (!game) return;

    currentlyPlaying.value = null;

    const gameToStop = gameList.value.find(g => g.uid === game.uid);
    const executableItem = gameToStop?.executables.find(exe => exe.name === executable.name);

    if (gameToStop && executableItem) {
        try {
            await invoke('stop_process', { exec_name: executable.filename! });
            addLog(`Processus arrêté : ${game.name} (${executable.name})`);
        } catch (error) {
            addLog('error', `Échec de l'arrêt du processus : ${formatError(error)}`);
        } finally {
            // L'état est réinitialisé même en cas d'échec : le processus a pu
            // être fermé en dehors de l'application.
            gameToStop.is_running = false;
            executableItem.is_running = false;
        }
    }
}

function formatError(error: unknown) {
    return error instanceof Error ? error.message : String(error);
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
        addLog('Déconnexion de la passerelle Discord.');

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
    addLog(`Connexion à la passerelle Discord pour : ${gameToTest.name}`);

    try {
        await invoke('connect_to_discord_rpc_3', {
            activity_json: JSON.stringify({ app_id: gameToTest.id }),
            action: 'connect',
        });
        isConnectedToRPC.value = true;
        gameToTest.is_running = true;
        currentlyPlaying.value = gameToTest.id;
    } catch (error) {
        addLog('error', `Échec de la connexion RPC : ${formatError(error)}`);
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
        <!-- Recherche -->
        <GameSearch
            :games="gameDB"
            :added-ids="addedGameIds"
            :is-loading="isFetching"
            @add="addGameToList"
            @refresh="fetchGameList()"
        />

        <p class="mt-2 flex items-center gap-1.5 px-1 text-xs text-subtle">
            <IconSpinner v-if="isFetching" class="h-3 w-3" />
            <span v-if="isFetching">Mise à jour du catalogue de jeux…</span>
            <span v-else>{{ gameDB.length.toLocaleString('fr-FR') }} jeux vérifiés disponibles</span>
        </p>

        <div class="mt-5 grid items-start gap-5 lg:grid-cols-[20rem_minmax(0,1fr)]">
            <!-- Colonne gauche : jeux ajoutés -->
            <section class="card overflow-hidden">
                <div class="card-header">
                    <h2 class="card-title">Ma liste</h2>
                    <span class="pill pill-neutral">{{ gameList.length }}</span>
                </div>

                <div v-if="gameList.length === 0" class="px-4 py-10 text-center">
                    <IconGamepad class="mx-auto h-8 w-8 text-subtle" />
                    <p class="mt-3 text-sm text-muted">Votre liste est vide.</p>
                    <p class="mt-1 text-xs text-subtle">Ajoutez un jeu depuis la barre de recherche.</p>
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
                            <div class="min-w-0 flex-1">
                                <div class="flex items-center gap-1.5">
                                    <span class="truncate text-sm font-medium">{{ game.name }}</span>
                                    <IconVerified class="h-4 w-4 shrink-0 text-brand" />
                                </div>
                                <span v-if="game.is_running" class="mt-1 inline-flex items-center gap-1.5 text-xs text-success">
                                    <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                                    En cours
                                </span>
                            </div>

                            <button
                                v-if="!game.is_running"
                                class="btn btn-ghost btn-icon h-7 w-7 opacity-0 transition-opacity group-hover:opacity-100 hover:text-danger"
                                title="Retirer de la liste"
                                @click.stop="removeGameFromList(game)"
                            >
                                <IconTrash class="h-4 w-4" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>

            <!-- Colonne droite : détail et actions -->
            <section class="card overflow-hidden">
                <template v-if="selectedGame">
                    <div class="card-header">
                        <div class="min-w-0">
                            <h2 class="truncate text-sm font-semibold">{{ selectedGame.name }}</h2>
                            <p class="mono mt-0.5 text-subtle">ID {{ selectedGame.id }}</p>
                        </div>
                        <span v-if="selectedGame.is_running" class="pill pill-success shrink-0">
                            <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                            En cours
                        </span>
                        <span v-else class="pill pill-neutral shrink-0">À l'arrêt</span>
                    </div>

                    <div class="space-y-5 p-4">
                        <div>
                            <h3 class="mb-2 text-xs font-semibold tracking-wider text-subtle uppercase">
                                Exécutables détectés par Discord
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
                                Autres noms
                            </h3>
                            <div class="flex flex-wrap gap-1.5">
                                <span v-for="alias in selectedGame.aliases" :key="alias" class="pill pill-neutral mono">
                                    {{ alias }}
                                </span>
                            </div>
                        </div>

                        <!-- Options avancées -->
                        <div class="border-t border-line pt-4">
                            <button
                                class="flex w-full items-center justify-between text-xs font-semibold tracking-wider text-subtle uppercase transition-colors hover:text-fg"
                                @click="showAdvanced = !showAdvanced"
                            >
                                Options avancées
                                <span class="text-base leading-none">{{ showAdvanced ? '−' : '+' }}</span>
                            </button>

                            <div v-if="showAdvanced" class="mt-3 rounded-app border border-line bg-panel-soft p-3">
                                <p class="text-sm font-medium">Rich Presence Discord</p>
                                <p class="mt-1 text-xs text-muted">
                                    Affiche le jeu sur votre profil sans lancer de processus.
                                    Fonctionnalité expérimentale : elle ne valide pas les quêtes.
                                </p>
                                <button
                                    class="btn mt-3 w-full"
                                    :class="isConnecting || isConnectedToRPC ? 'btn-danger' : 'btn-secondary'"
                                    @click="handleTestRPC(selectedGame)"
                                >
                                    {{ isConnecting || isConnectedToRPC ? 'Se déconnecter de Discord' : 'Connecter le Rich Presence' }}
                                </button>
                            </div>
                        </div>
                    </div>
                </template>

                <!-- Aucun jeu sélectionné : guide de démarrage -->
                <div v-else class="px-6 py-12">
                    <div class="mx-auto max-w-sm text-center">
                        <IconGamepad class="mx-auto h-10 w-10 text-subtle" />
                        <h2 class="mt-4 text-base font-semibold">Aucun jeu sélectionné</h2>
                        <p class="mt-1 text-sm text-muted">Trois étapes suffisent pour démarrer.</p>
                    </div>

                    <ol class="mx-auto mt-6 max-w-sm space-y-3">
                        <li
                            v-for="(step, index) in startSteps"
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

                <!-- Bandeau d'état -->
                <div class="border-t border-line bg-panel-soft px-4 py-3">
                    <p v-if="runningGame" class="flex items-center gap-2 text-xs text-muted">
                        <span class="h-1.5 w-1.5 animate-pulse rounded-full bg-success"></span>
                        Discord devrait afficher <strong class="font-medium text-fg">{{ runningGame.name }}</strong> sur votre profil.
                    </p>
                    <p v-else class="text-xs text-subtle">
                        Aucune activité en cours. Vérifiez votre profil Discord après le lancement d'un jeu.
                    </p>
                </div>
            </section>
        </div>

        <!-- Dialogue : avertissement Rich Presence -->
        <AppDialog
            :open="isDialogOpen && dialogKey === 'rpc_message_1'"
            title="Fonctionnalité expérimentale"
            @close="hideDialog"
        >
            <p>
                Cette option simule une activité en envoyant un signal RPC avec l'identifiant
                d'un vrai jeu, au lieu de laisser Discord détecter un processus réellement en cours.
            </p>
            <p>
                Discord peut considérer ce comportement comme du « self-botting » et signaler
                votre compte. Cette option ne valide par ailleurs pas les quêtes.
            </p>
            <template #actions>
                <button class="btn btn-secondary" @click="hideDialog">Annuler</button>
                <button class="btn btn-primary" @click="continueRPCRisk(selectedGame)">Continuer malgré tout</button>
            </template>
        </AppDialog>

        <!-- Dialogue : aucun jeu sélectionné -->
        <AppDialog
            :open="isDialogOpen && dialogKey === 'no_game_selected'"
            title="Aucun jeu sélectionné"
            @close="hideDialog"
        >
            <p>Sélectionnez d'abord un jeu dans votre liste, à gauche.</p>
            <template #actions>
                <button class="btn btn-primary" @click="hideDialog">J'ai compris</button>
            </template>
        </AppDialog>
    </div>
</template>
