<script setup lang="ts">
import { computed, ref } from 'vue';
import { LogType, useGlobalState } from '@/composables/app-state';
import { useI18n } from '@/i18n';
import IconTrash from '@/components/IconTrash.vue';

const { logs, clearLogs } = useGlobalState();
const { t, locale } = useI18n();

const FILTERS = ['all', 'info', 'warning', 'error', 'debug'] as const;

type FilterKey = typeof FILTERS[number];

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
    return new Date(timestamp).toLocaleTimeString(locale.value);
}

/** Copies the lines currently shown, ready to paste in a bug report. */
async function copyLogs() {
    const content = filteredLogs.value
        .map(log => `[${formatTime(log.timestamp)}] [${t.value.log.types[log.type]}] ${log.message}`)
        .join('\n');

    try {
        await navigator.clipboard.writeText(content);
        copied.value = true;
        setTimeout(() => { copied.value = false; }, 1500);
    } catch (error) {
        console.error('The log could not be copied:', error);
    }
}
</script>

<template>
    <div class="mx-auto max-w-6xl px-5 py-6">
        <header class="mb-4">
            <h1 class="text-lg font-semibold">{{ t.log.title }}</h1>
            <p class="mt-1 text-sm text-muted">
                {{ t.log.intro }}
            </p>
        </header>

        <section class="card overflow-hidden">
            <div class="card-header flex-wrap">
                <div class="flex flex-wrap items-center gap-1">
                    <button
                        v-for="filter in FILTERS"
                        :key="filter"
                        class="rounded-app px-2.5 py-1 text-xs font-medium transition-colors"
                        :class="activeFilter === filter
                            ? 'bg-brand-soft text-brand'
                            : 'text-muted hover:bg-panel-hover hover:text-fg'"
                        @click="activeFilter = filter"
                    >
                        {{ t.log.filters[filter] }}
                    </button>
                </div>

                <div class="flex items-center gap-2">
                    <button class="btn btn-secondary btn-sm" :disabled="filteredLogs.length === 0" @click="copyLogs">
                        {{ copied ? t.log.copied : t.log.copy }}
                    </button>
                    <button class="btn btn-ghost btn-sm" :disabled="logs.length === 0" @click="clearLogs">
                        <IconTrash class="h-3.5 w-3.5" />
                        {{ t.log.clear }}
                    </button>
                </div>
            </div>

            <div class="max-h-[62vh] min-h-[16rem] overflow-y-auto p-2">
                <p v-if="filteredLogs.length === 0" class="py-16 text-center text-sm text-subtle">
                    {{ t.log.empty }}
                </p>

                <ul v-else class="space-y-0.5">
                    <li
                        v-for="(log, index) in filteredLogs"
                        :key="index"
                        class="mono flex gap-3 rounded-md px-2 py-1 hover:bg-panel-hover"
                    >
                        <span class="shrink-0 text-subtle">{{ formatTime(log.timestamp) }}</span>
                        <span class="w-28 shrink-0 font-semibold" :class="TYPE_CLASSES[log.type]">
                            {{ t.log.types[log.type] }}
                        </span>
                        <span class="min-w-0 flex-1 break-words text-muted">{{ log.message }}</span>
                    </li>
                </ul>
            </div>
        </section>
    </div>
</template>
