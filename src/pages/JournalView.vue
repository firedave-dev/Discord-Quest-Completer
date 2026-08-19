<script setup lang="ts">
import { computed, ref } from 'vue';
import { LOG_LABELS, LogType, useGlobalState } from '@/composables/app-state';
import IconTrash from '@/components/IconTrash.vue';

const { logs, clearLogs } = useGlobalState();

const FILTERS = [
    { key: 'all', label: 'Tout' },
    { key: 'info', label: 'Infos' },
    { key: 'warning', label: 'Avertissements' },
    { key: 'error', label: 'Erreurs' },
    { key: 'debug', label: 'Débogage' },
] as const;

type FilterKey = typeof FILTERS[number]['key'];

const activeFilter = ref<FilterKey>('all');

const filteredLogs = computed(() => {
    if (activeFilter.value === 'all') return logs.value;
    return logs.value.filter(log => log.type === activeFilter.value);
});

const TYPE_CLASSES: Record<LogType, string> = {
    info: 'text-brand',
    error: 'text-danger',
    warning: 'text-warning',
    debug: 'text-subtle',
};

const copied = ref(false);

function formatTime(timestamp: Date) {
    return new Date(timestamp).toLocaleTimeString('fr-FR');
}

/** Copie le journal filtré dans le presse-papiers, pour un rapport de bug. */
async function copyLogs() {
    const content = filteredLogs.value
        .map(log => `[${formatTime(log.timestamp)}] [${LOG_LABELS[log.type]}] ${log.message}`)
        .join('\n');

    try {
        await navigator.clipboard.writeText(content);
        copied.value = true;
        setTimeout(() => { copied.value = false; }, 1500);
    } catch (error) {
        console.error('Copie impossible :', error);
    }
}
</script>

<template>
    <div class="mx-auto max-w-6xl px-5 py-6">
        <header class="mb-4">
            <h1 class="text-lg font-semibold">Journal d'activité</h1>
            <p class="mt-1 text-sm text-muted">
                Historique des actions de l'application. Utile pour comprendre un
                problème ou joindre des détails à un signalement.
            </p>
        </header>

        <section class="card overflow-hidden">
            <div class="card-header flex-wrap">
                <div class="flex flex-wrap items-center gap-1">
                    <button
                        v-for="filter in FILTERS"
                        :key="filter.key"
                        class="rounded-app px-2.5 py-1 text-xs font-medium transition-colors"
                        :class="activeFilter === filter.key
                            ? 'bg-brand-soft text-brand'
                            : 'text-muted hover:bg-panel-hover hover:text-fg'"
                        @click="activeFilter = filter.key"
                    >
                        {{ filter.label }}
                    </button>
                </div>

                <div class="flex items-center gap-2">
                    <button class="btn btn-secondary btn-sm" :disabled="filteredLogs.length === 0" @click="copyLogs">
                        {{ copied ? 'Copié !' : 'Copier' }}
                    </button>
                    <button class="btn btn-ghost btn-sm" :disabled="logs.length === 0" @click="clearLogs">
                        <IconTrash class="h-3.5 w-3.5" />
                        Vider
                    </button>
                </div>
            </div>

            <div class="max-h-[62vh] min-h-[16rem] overflow-y-auto p-2">
                <p v-if="filteredLogs.length === 0" class="py-16 text-center text-sm text-subtle">
                    Aucune entrée à afficher.
                </p>

                <ul v-else class="space-y-0.5">
                    <li
                        v-for="(log, index) in filteredLogs"
                        :key="index"
                        class="mono flex gap-3 rounded-md px-2 py-1 hover:bg-panel-hover"
                    >
                        <span class="shrink-0 text-subtle">{{ formatTime(log.timestamp) }}</span>
                        <span class="w-28 shrink-0 font-semibold" :class="TYPE_CLASSES[log.type]">
                            {{ LOG_LABELS[log.type] }}
                        </span>
                        <span class="min-w-0 flex-1 break-words text-muted">{{ log.message }}</span>
                    </li>
                </ul>
            </div>
        </section>
    </div>
</template>
