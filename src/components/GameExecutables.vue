<script setup lang="ts">
import { computed, inject } from 'vue';
import { path } from '@tauri-apps/api';
import { EXECUTABLE_OS, GameActionsKey, OS_LABELS } from '@/constants/constants';
import { GameActionsProvider, type Game, type GameExecutable } from '@/types/types';
import IconPlay from './IconPlay.vue';
import IconStop from './IconStop.vue';

const props = defineProps<{
    game: Game
}>();

const emit = defineEmits<{
    play: [{ game: Game, executable: GameExecutable }]
    stop: [{ game: Game, executable: GameExecutable }]
    install_and_play: [{ game: Game, executable: GameExecutable }]
}>();

const gameActions = inject<GameActionsProvider>(GameActionsKey);

const filteredExecutables = computed(() => {
    return props.game.executables.filter(executable => {
        // Linux et macOS ne sont pas encore pris en charge.
        return executable.os !== EXECUTABLE_OS.LINUX && executable.os !== EXECUTABLE_OS.DARWIN
            && !hasIllegalCharacters(executable.name);
    });
});

function osLabel(os: string) {
    return OS_LABELS[os] ?? os;
}

/** Découpe le chemin de l'exécutable en segments lisibles (fil d'Ariane). */
function splitExecutableName(executable: GameExecutable) {
    const allSections = executable.name.split(/\|\//);

    const last = allSections[allSections.length - 1];
    // On retire l'extension ; s'il n'y en a pas, on garde le segment tel quel.
    const name = last?.split('.').slice(0, -1).join('.') || last;
    return [
        ...allSections.slice(0, -1),
        name,
    ];
}

function getExecutablePath(executable: GameExecutable) {
    const allSections = executable.name.split(/\|\//);
    return allSections.slice(0, -1).join(path.sep());
}

function getFilename(executable: GameExecutable) {
    return executable.name.split(/\|\//).pop();
}

function hasIllegalCharacters(value: string) {
    const illegalChars = ['>', '<', ':', '"', '|', '?', '*'];
    return illegalChars.some(char => value.includes(char));
}

/** Complète l'exécutable avec les informations attendues par le backend Rust. */
function toPayloadExecutable(executable: GameExecutable): GameExecutable {
    return {
        ...executable,
        path: getExecutablePath(executable),
        segments: splitExecutableName(executable).length,
        filename: getFilename(executable),
    };
}

function handleLaunch(executable: GameExecutable) {
    const payload = { game: props.game, executable: toPayloadExecutable(executable) };

    if (executable.is_running) {
        emit('stop', payload);
        return;
    }

    // Le faux exécutable doit exister avant d'être lancé.
    if (!gameActions?.isGameExecutableInstalled(executable)) {
        emit('install_and_play', payload);
    } else {
        emit('play', payload);
    }
}
</script>

<template>
    <div class="space-y-2">
        <p v-if="filteredExecutables.length === 0" class="rounded-app bg-panel-soft px-3 py-4 text-center text-sm text-muted">
            Aucun exécutable compatible Windows pour ce jeu.
        </p>

        <div
            v-for="executable in filteredExecutables"
            :key="executable.name"
            class="flex items-center gap-3 rounded-app border border-line bg-panel-soft px-3 py-2.5"
        >
            <span class="pill pill-neutral shrink-0">{{ osLabel(executable.os) }}</span>

            <!-- Chemin de l'exécutable : défile horizontalement s'il est trop long. -->
            <div class="min-w-0 flex-1 overflow-hidden">
                <div class="fade-right scrollbar-none flex flex-nowrap gap-1 overflow-x-auto pr-3">
                    <span
                        v-for="(section, i) in splitExecutableName(executable)"
                        :key="i"
                        class="mono rounded-md border border-line bg-panel px-1.5 py-0.5 whitespace-nowrap text-muted"
                    >
                        {{ section }}
                    </span>
                </div>
            </div>

            <button
                class="btn btn-sm shrink-0"
                :class="gameActions?.isExecutableRunning(executable) ? 'btn-danger' : 'btn-success'"
                @click="handleLaunch(executable)"
            >
                <component :is="gameActions?.isExecutableRunning(executable) ? IconStop : IconPlay" class="h-3 w-3" />
                {{ gameActions?.isExecutableRunning(executable) ? 'Arrêter' : 'Lancer' }}
            </button>
        </div>
    </div>
</template>
