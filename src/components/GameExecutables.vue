<script setup lang="ts">
import { computed } from 'vue';
import { OS_LABELS } from '@/constants/constants';
import type { Game, GameExecutable } from '@/types/types';
import { useSimulations } from '@/composables/simulations';
import { useI18n } from '@/i18n';
import { formatCountdown } from '@/utils/duration';
import { splitExecutableName, supportedExecutables, toPayloadExecutable } from '@/utils/executables';
import IconPlay from './IconPlay.vue';
import IconStop from './IconStop.vue';

const props = defineProps<{
    game: Game
}>();

const { t } = useI18n();
const { remainingMs, start, stop } = useSimulations();

const filteredExecutables = computed(() => supportedExecutables(props.game));

function osLabel(os: string) {
    return OS_LABELS[os] ?? os;
}

function toggle(executable: GameExecutable) {
    const action = executable.is_running ? stop : start;
    action(props.game, toPayloadExecutable(executable));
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

            <!-- Time left before the automatic stop -->
            <span
                v-if="remainingMs(executable) !== null"
                class="mono shrink-0 text-sm font-semibold tabular-nums"
                :title="t.executables.timeLeft"
            >
                {{ formatCountdown(remainingMs(executable) ?? 0) }}
            </span>

            <button
                class="btn btn-sm shrink-0"
                :class="executable.is_running ? 'btn-danger' : 'btn-success'"
                :disabled="executable.is_busy"
                @click="toggle(executable)"
            >
                <component :is="executable.is_running ? IconStop : IconPlay" class="h-3 w-3" />
                {{ executable.is_running ? t.executables.stop : t.executables.start }}
            </button>
        </div>
    </div>
</template>
