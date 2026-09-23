<script setup lang="ts">
import { computed } from 'vue';
import { useGameLibrary } from '@/composables/game-library';
import {
    formatCountdown,
    formatDuration,
    ROTATION_LIMITS,
    ROTATION_SOURCE_HINTS,
    ROTATION_SOURCE_LABELS,
    RotationSource,
    useRotation,
    type RotationStep,
} from '@/composables/rotation';
import IconPlay from '@/components/IconPlay.vue';
import IconStop from '@/components/IconStop.vue';
import IconGamepad from '@/components/IconGamepad.vue';
import IconVerified from '@/components/IconVerified.vue';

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

const STATUS_LABELS: Record<RotationStep['status'], string> = {
    pending: 'En attente',
    running: 'En cours',
    done: 'Terminé',
    failed: 'Échec',
    skipped: 'Passé',
};

const STATUS_CLASSES: Record<RotationStep['status'], string> = {
    pending: 'pill-neutral',
    running: 'pill-success',
    done: 'pill-brand',
    failed: 'pill-danger',
    skipped: 'pill-neutral',
};

/** Résumé du cycle tel qu'il sera exécuté, affiché avant le démarrage. */
const summary = computed(() => {
    const low = Math.min(minMinutes.value, maxMinutes.value);
    const high = Math.max(minMinutes.value, maxMinutes.value);
    const shortest = formatDuration(count.value * low * 60_000);
    const longest = formatDuration(count.value * high * 60_000);
    return low === high
        ? `${count.value} jeu(x) × ${low} min, soit ${shortest} au total.`
        : `${count.value} jeu(x) × ${low} à ${high} min, soit entre ${shortest} et ${longest} au total.`;
});

const progressPercent = computed(() => `${Math.round(stepProgress.value * 100)}%`);

/** Une valeur numérique saisie, ramenée dans ses bornes. */
function clampInput(event: Event, min: number, max: number, fallback: number) {
    const parsed = Number.parseInt((event.target as HTMLInputElement).value, 10);
    if (Number.isNaN(parsed)) return fallback;
    return Math.min(max, Math.max(min, parsed));
}

function onMinInput(event: Event) {
    minMinutes.value = clampInput(event, ROTATION_LIMITS.minMinutes, ROTATION_LIMITS.maxMinutes, minMinutes.value);
    if (maxMinutes.value < minMinutes.value) maxMinutes.value = minMinutes.value;
}

function onMaxInput(event: Event) {
    maxMinutes.value = clampInput(event, ROTATION_LIMITS.minMinutes, ROTATION_LIMITS.maxMinutes, maxMinutes.value);
    if (maxMinutes.value < minMinutes.value) minMinutes.value = maxMinutes.value;
}

function onCountInput(event: Event) {
    count.value = clampInput(event, ROTATION_LIMITS.minCount, ROTATION_LIMITS.maxCount, count.value);
}
</script>

<template>
    <div class="mx-auto max-w-6xl px-5 py-6">
        <header class="mb-5">
            <h1 class="text-lg font-semibold tracking-tight">Rotation automatique</h1>
            <p class="mt-1 text-sm text-muted">
                Enchaîne plusieurs jeux l'un après l'autre, chacun pendant une durée tirée au
                hasard entre vos deux bornes. Un seul jeu tourne à la fois.
            </p>
        </header>

        <div class="grid items-start gap-5 lg:grid-cols-[22rem_minmax(0,1fr)]">
            <!-- Colonne gauche : reglages -->
            <section class="card">
                <div class="card-header">
                    <h2 class="card-title">Réglages</h2>
                    <span class="pill pill-neutral">{{ gameList.length }} dans ma liste</span>
                </div>

                <div class="space-y-4 p-4">
                    <!-- Source des jeux -->
                    <fieldset :disabled="isRunning" class="space-y-1.5">
                        <legend class="mb-2 text-xs font-semibold tracking-wide text-muted uppercase">
                            Quels jeux ?
                        </legend>
                        <label
                            v-for="option in SOURCES"
                            :key="option"
                            class="flex cursor-pointer items-center gap-2.5 rounded-app border px-3 py-2 transition-colors"
                            :class="[
                                source === option ? 'border-brand/60 bg-brand-soft' : 'border-line hover:bg-panel-hover',
                                isRunning ? 'cursor-not-allowed opacity-60' : '',
                            ]"
                            :title="ROTATION_SOURCE_HINTS[option]"
                        >
                            <input v-model="source" type="radio" :value="option" class="accent-brand" />
                            <span class="truncate text-sm font-medium">{{ ROTATION_SOURCE_LABELS[option] }}</span>
                        </label>
                        <!-- Seule l'option retenue est detaillee : le panneau doit tenir
                             sans defilement a la hauteur de fenetre par defaut. -->
                        <p class="px-1 pt-1 text-xs text-subtle">{{ ROTATION_SOURCE_HINTS[source] }}</p>
                    </fieldset>

                    <!-- Durees et nombre -->
                    <fieldset :disabled="isRunning">
                        <legend class="mb-2 text-xs font-semibold tracking-wide text-muted uppercase">
                            Durées et nombre
                        </legend>

                        <div class="grid grid-cols-3 gap-2">
                            <label class="block">
                                <span class="mb-1.5 block text-xs text-muted">Min. (min)</span>
                                <input
                                    class="input px-2.5 py-2"
                                    type="number"
                                    inputmode="numeric"
                                    :min="ROTATION_LIMITS.minMinutes"
                                    :max="ROTATION_LIMITS.maxMinutes"
                                    :value="minMinutes"
                                    @change="onMinInput"
                                />
                            </label>
                            <label class="block">
                                <span class="mb-1.5 block text-xs text-muted">Max. (min)</span>
                                <input
                                    class="input px-2.5 py-2"
                                    type="number"
                                    inputmode="numeric"
                                    :min="ROTATION_LIMITS.minMinutes"
                                    :max="ROTATION_LIMITS.maxMinutes"
                                    :value="maxMinutes"
                                    @change="onMaxInput"
                                />
                            </label>
                            <label class="block">
                                <span class="mb-1.5 block text-xs text-muted">Nb de jeux</span>
                                <input
                                    class="input px-2.5 py-2"
                                    type="number"
                                    inputmode="numeric"
                                    :min="ROTATION_LIMITS.minCount"
                                    :max="ROTATION_LIMITS.maxCount"
                                    :value="count"
                                    @change="onCountInput"
                                />
                            </label>
                        </div>

                        <p class="mt-2 text-xs text-subtle">{{ summary }}</p>
                    </fieldset>

                    <p v-if="error" class="rounded-app bg-danger-soft px-3 py-2 text-xs text-danger">
                        {{ error }}
                    </p>

                    <div class="flex gap-2">
                        <button v-if="!isRunning" class="btn btn-primary flex-1" @click="start">
                            <IconPlay class="h-3.5 w-3.5" />
                            Démarrer la rotation
                        </button>
                        <template v-else>
                            <button class="btn btn-danger flex-1" @click="stop">
                                <IconStop class="h-3.5 w-3.5" />
                                Arrêter
                            </button>
                            <button class="btn btn-secondary" title="Passer au jeu suivant" @click="skip">
                                Passer
                            </button>
                        </template>
                    </div>
                </div>
            </section>

            <!-- Colonne droite : deroulement -->
            <section class="space-y-5">
                <!-- Etape en cours -->
                <div v-if="isRunning && currentStep" class="card p-4">
                    <div class="flex items-baseline justify-between gap-3">
                        <div class="min-w-0">
                            <span class="text-xs font-medium text-muted">
                                Jeu {{ currentIndex + 1 }} sur {{ steps.length }}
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
                            <dt>Durée de l'étape :</dt>
                            <dd class="text-fg">{{ formatDuration(currentStep.durationMs) }}</dd>
                        </div>
                        <div class="flex gap-1.5">
                            <dt>Restant sur le cycle :</dt>
                            <dd class="text-fg">{{ formatDuration(totalRemainingMs) }}</dd>
                        </div>
                        <div v-if="nextStep" class="flex min-w-0 gap-1.5">
                            <dt>Suivant :</dt>
                            <dd class="truncate text-fg">{{ nextStep.game.name }}</dd>
                        </div>
                    </dl>

                    <p class="mt-3 text-xs text-subtle">
                        La fenêtre de simulation s'ouvre pour chaque jeu, puis se ferme
                        automatiquement à la fin de son temps.
                    </p>
                </div>

                <!-- File d'attente -->
                <div class="card overflow-hidden">
                    <div class="card-header">
                        <h2 class="card-title">File d'attente</h2>
                        <div class="flex items-center gap-2">
                            <span v-if="steps.length" class="pill pill-neutral">
                                {{ completedCount }} / {{ steps.length }}
                            </span>
                            <button
                                v-if="steps.length && !isRunning"
                                class="btn btn-ghost btn-sm"
                                @click="reset"
                            >
                                Effacer
                            </button>
                        </div>
                    </div>

                    <div v-if="steps.length === 0" class="px-4 py-12 text-center">
                        <IconGamepad class="mx-auto h-8 w-8 text-subtle" />
                        <p class="mt-3 text-sm text-muted">Aucune rotation en cours.</p>
                        <p class="mt-1 text-xs text-subtle">
                            Réglez les durées à gauche, puis démarrez : la file s'affichera ici.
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

                            <div class="min-w-0 flex-1">
                                <span class="block truncate text-sm font-medium">{{ step.game.name }}</span>
                                <span class="mono block truncate text-subtle">{{ step.executable.filename }}</span>
                            </div>

                            <span class="shrink-0 text-xs text-muted">{{ formatDuration(step.durationMs) }}</span>
                            <span class="pill shrink-0" :class="STATUS_CLASSES[step.status]">
                                {{ STATUS_LABELS[step.status] }}
                            </span>
                        </li>
                    </ul>

                    <div
                        v-if="steps.length && !isRunning"
                        class="border-t border-line px-4 py-2.5 text-xs text-subtle"
                    >
                        Cycle planifié : {{ formatDuration(plannedTotalMs) }}.
                    </div>
                </div>
            </section>
        </div>
    </div>
</template>
