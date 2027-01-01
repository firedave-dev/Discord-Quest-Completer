<script setup lang="ts">
import { computed, watch } from 'vue';
import { useGameLibrary } from '@/composables/game-library';
import {
    ROTATION_LIMITS,
    RotationSource,
    useRotation,
    type RotationStep,
} from '@/composables/rotation';
import { useI18n } from '@/i18n';
import { formatCountdown, formatDuration } from '@/utils/duration';
import GameArt from '@/components/GameArt.vue';
import NumberField from '@/components/NumberField.vue';
import IconPlay from '@/components/IconPlay.vue';
import IconStop from '@/components/IconStop.vue';
import IconGamepad from '@/components/IconGamepad.vue';
import IconVerified from '@/components/IconVerified.vue';

const { t } = useI18n();
const { gameList } = useGameLibrary();
const {
    minMinutes,
    maxMinutes,
    count,
    source,
    steps,
    currentIndex,
    currentStep,
    nextStep,
    completedCount,
    isRunning,
    error,
    stepRemainingMs,
    stepProgress,
    totalRemainingMs,
    plannedTotalMs,
    start,
    stop,
    skip,
    reset,
} = useRotation();

const SOURCES = [
    RotationSource.LIST,
    RotationSource.LIST_THEN_RANDOM,
    RotationSource.RANDOM,
] as const;

const STATUS_CLASSES: Record<RotationStep['status'], string> = {
    pending: 'pill-neutral',
    running: 'pill-success',
    done: 'pill-brand',
    failed: 'pill-danger',
    skipped: 'pill-neutral',
};

/** Total time to expect with the current settings. */
const summary = computed(() => {
    const low = minMinutes.value;
    const high = maxMinutes.value;
    const shortest = formatDuration(count.value * low * 60_000);
    const longest = formatDuration(count.value * high * 60_000);
    return low === high
        ? t.value.rotation.summaryFixed(count.value, low, shortest)
        : t.value.rotation.summaryRange(count.value, low, high, shortest, longest);
});

const progressPercent = computed(() => `${Math.round(stepProgress.value * 100)}%`);

// The minimum can never exceed the maximum: changing one moves the other if needed.
watch(minMinutes, min => { if (maxMinutes.value < min) maxMinutes.value = min; });
watch(maxMinutes, max => { if (minMinutes.value > max) minMinutes.value = max; });
</script>

<template>
    <div class="mx-auto max-w-6xl px-5 py-6">
        <header class="mb-5">
            <h1 class="text-lg font-semibold tracking-tight">{{ t.rotation.title }}</h1>
            <p class="mt-1 text-sm text-muted">
                {{ t.rotation.intro }}
            </p>
        </header>

        <div class="grid items-start gap-5 lg:grid-cols-[22rem_minmax(0,1fr)]">
            <!-- Left column: settings -->
            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">{{ t.rotation.settings }}</h2>
                    <span class="pill pill-neutral">{{ t.rotation.inMyList(gameList.length) }}</span>
                </div>

                <div class="space-y-4 p-4">
                    <!-- Which games -->
                    <fieldset :disabled="isRunning" class="space-y-1.5">
                        <legend class="mb-2 text-xs font-semibold tracking-wide text-muted uppercase">
                            {{ t.rotation.whichGames }}
                        </legend>
                        <label
                            v-for="option in SOURCES"
                            :key="option"
                            class="flex cursor-pointer items-center gap-2.5 rounded-app border px-3 py-2 transition-colors"
                            :class="[
                                source === option ? 'border-brand/60 bg-brand-soft' : 'border-line hover:bg-panel-hover',
                                isRunning ? 'cursor-not-allowed opacity-60' : '',
                            ]"
                            :title="t.rotation.sourceHints[option]"
                        >
                            <input v-model="source" type="radio" :value="option" class="accent-brand" />
                            <span class="truncate text-sm font-medium">{{ t.rotation.sources[option] }}</span>
                        </label>
                        <p class="px-1 pt-1 text-xs text-subtle">{{ t.rotation.sourceHints[source] }}</p>
                    </fieldset>

                    <!-- Times and number of games -->
                    <fieldset :disabled="isRunning">
                        <legend class="mb-2 text-xs font-semibold tracking-wide text-muted uppercase">
                            {{ t.rotation.timesAndCount }}
                        </legend>

                        <div class="grid grid-cols-3 gap-2">
                            <NumberField
                                v-model="minMinutes"
                                :label="t.rotation.min"
                                :min="ROTATION_LIMITS.minMinutes"
                                :max="ROTATION_LIMITS.maxMinutes"
                            />
                            <NumberField
                                v-model="maxMinutes"
                                :label="t.rotation.max"
                                :min="ROTATION_LIMITS.minMinutes"
                                :max="ROTATION_LIMITS.maxMinutes"
                            />
                            <NumberField
                                v-model="count"
                                :label="t.rotation.count"
                                :min="ROTATION_LIMITS.minCount"
                                :max="ROTATION_LIMITS.maxCount"
                            />
                        </div>

                        <p class="mt-2 text-xs text-muted">{{ summary }}</p>
                        <p class="mt-1 text-xs text-subtle">
                            {{ t.rotation.limits(ROTATION_LIMITS.maxMinutes, ROTATION_LIMITS.maxCount) }}
                        </p>
                    </fieldset>

                    <p v-if="error" class="rounded-app bg-danger-soft px-3 py-2 text-xs text-danger">
                        {{ error }}
                    </p>

                    <div class="flex gap-2">
                        <button v-if="!isRunning" class="btn btn-primary flex-1" @click="start">
                            <IconPlay class="h-3.5 w-3.5" />
                            {{ t.rotation.start }}
                        </button>
                        <template v-else>
                            <button class="btn btn-danger flex-1" @click="stop">
                                <IconStop class="h-3.5 w-3.5" />
                                {{ t.rotation.stop }}
                            </button>
                            <button class="btn btn-secondary" :title="t.rotation.skipHint" @click="skip">
                                {{ t.rotation.skip }}
                            </button>
                        </template>
                    </div>
                </div>
            </section>

            <!-- Right column: progress -->
            <section class="space-y-5">
                <!-- Current game -->
                <div v-if="isRunning && currentStep" class="card p-4">
                    <div class="flex items-center gap-3">
                        <GameArt :game="currentStep.game" :resolution="256" class="h-16 w-16 rounded-app text-xl" />
                        <div class="min-w-0 flex-1">
                            <span class="text-xs font-medium text-muted">
                                {{ t.rotation.position(currentIndex + 1, steps.length) }}
                            </span>
                            <h2 class="mt-0.5 flex items-center gap-1.5 text-base font-semibold">
                                <span class="truncate">{{ currentStep.game.name }}</span>
                                <IconVerified class="h-4 w-4 shrink-0 text-brand" />
                            </h2>
                        </div>
                        <span class="mono shrink-0 text-2xl font-semibold tabular-nums">
                            {{ formatCountdown(stepRemainingMs) }}
                        </span>
                    </div>

                    <div class="mt-3 h-1.5 overflow-hidden rounded-full bg-panel-soft">
                        <div
                            class="h-full rounded-full bg-brand transition-[width] duration-1000 ease-linear"
                            :style="{ width: progressPercent }"
                        ></div>
                    </div>

                    <dl class="mt-3 flex flex-wrap gap-x-6 gap-y-1 text-xs text-muted">
                        <div class="flex gap-1.5">
                            <dt>{{ t.rotation.stepDuration }}</dt>
                            <dd class="text-fg">{{ formatDuration(currentStep.durationMs) }}</dd>
                        </div>
                        <div class="flex gap-1.5">
                            <dt>{{ t.rotation.cycleRemaining }}</dt>
                            <dd class="text-fg">{{ formatDuration(totalRemainingMs) }}</dd>
                        </div>
                        <div v-if="nextStep" class="flex min-w-0 gap-1.5">
                            <dt>{{ t.rotation.next }}</dt>
                            <dd class="truncate text-fg">{{ nextStep.game.name }}</dd>
                        </div>
                    </dl>

                    <p class="mt-3 text-xs text-subtle">
                        {{ t.rotation.windowHint }}
                    </p>
                </div>

                <!-- Queue -->
                <div class="card overflow-hidden">
                    <div class="card-header">
                        <h2 class="card-title">{{ t.rotation.queue }}</h2>
                        <div class="flex items-center gap-2">
                            <span v-if="steps.length" class="pill pill-neutral">
                                {{ completedCount }} / {{ steps.length }}
                            </span>
                            <button
                                v-if="steps.length && !isRunning"
                                class="btn btn-ghost btn-sm"
                                @click="reset"
                            >
                                {{ t.rotation.clear }}
                            </button>
                        </div>
                    </div>

                    <div v-if="steps.length === 0" class="px-4 py-12 text-center">
                        <IconGamepad class="mx-auto h-8 w-8 text-subtle" />
                        <p class="mt-3 text-sm text-muted">{{ t.rotation.noQueue }}</p>
                        <p class="mt-1 text-xs text-subtle">
                            {{ t.rotation.noQueueHint }}
                        </p>
                    </div>

                    <ul v-else class="max-h-[55vh] overflow-y-auto p-2">
                        <li
                            v-for="(step, index) in steps"
                            :key="`${step.game.id}-${index}`"
                            class="flex items-center gap-3 rounded-app border px-3 py-2.5"
                            :class="index === currentIndex
                                ? 'border-brand/60 bg-brand-soft'
                                : 'border-transparent'"
                        >
                            <span class="mono w-6 shrink-0 text-right text-subtle">{{ index + 1 }}</span>
                            <GameArt :game="step.game" class="h-9 w-9" />

                            <div class="min-w-0 flex-1">
                                <span class="block truncate text-sm font-medium">{{ step.game.name }}</span>
                                <span class="mono block truncate text-subtle">{{ step.executable.filename }}</span>
                            </div>

                            <span class="shrink-0 text-xs text-muted">{{ formatDuration(step.durationMs) }}</span>
                            <span class="pill shrink-0" :class="STATUS_CLASSES[step.status]">
                                {{ t.rotation.status[step.status] }}
                            </span>
                        </li>
                    </ul>

                    <div
                        v-if="steps.length && !isRunning"
                        class="border-t border-line px-4 py-2.5 text-xs text-subtle"
                    >
                        {{ t.rotation.plannedTotal(formatDuration(plannedTotalMs)) }}
                    </div>
                </div>
            </section>
        </div>
    </div>
</template>
