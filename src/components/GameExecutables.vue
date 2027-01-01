<script setup lang="ts">
import { computed, inject } from 'vue';
import { GameActionsKey, OS_LABELS } from '@/constants/constants';
import { GameActionsProvider, type Game, type GameExecutable } from '@/types/types';
import { useI18n } from '@/i18n';
import { isSupportedExecutable, splitExecutableName, toPayloadExecutable } from '@/utils/executables';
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

const { t } = useI18n();

const gameActions = inject<GameActionsProvider>(GameActionsKey);

const filteredExecutables = computed(() => props.game.executables.filter(isSupportedExecutable));

function osLabel(os: string) {
    return OS_LABELS[os] ?? os;
}

function handleLaunch(executable: GameExecutable) {
    const payload = { game: props.game, executable: toPayloadExecutable(executable) };

    if (executable.is_running) {
        emit('stop', payload);
        return;
    }

    // The simulation file must be created before it can be started.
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
            {{ t.executables.none }}
        </p>

        <div
            v-for="executable in filteredExecutables"
            :key="executable.name"
            class="flex items-center gap-3 rounded-app border border-line bg-panel-soft px-3 py-2.5"
        >
            <span class="pill pill-neutral shrink-0">{{ osLabel(executable.os) }}</span>

            <!-- Path of the executable; scrolls sideways when it is too long. -->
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
                {{ gameActions?.isExecutableRunning(executable) ? t.executables.stop : t.executables.start }}
            </button>
        </div>
    </div>
</template>
