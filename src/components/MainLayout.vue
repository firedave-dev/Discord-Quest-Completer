<script setup lang="ts">
import { computed } from 'vue';
import { Pages, useGlobalState } from '@/composables/app-state';
import { ThemeMode, THEME_LABELS, useTheme } from '@/composables/use-theme';
import { APP } from '@/constants/constants';
import { openExternal } from '@/utils/open-external';
import IconGitHub from './IconGitHub.vue';
import IconSun from './IconSun.vue';
import IconMoon from './IconMoon.vue';
import IconMonitor from './IconMonitor.vue';

const { page, setPage } = useGlobalState();
const { mode, cycleTheme } = useTheme();

const NAV_ITEMS = [
  { key: Pages.HOME, label: 'Accueil' },
  { key: Pages.ROTATION, label: 'Rotation' },
  { key: Pages.JOURNAL, label: 'Journal' },
] as const;

const themeIcon = computed(() => ({
  [ThemeMode.SYSTEM]: IconMonitor,
  [ThemeMode.LIGHT]: IconSun,
  [ThemeMode.DARK]: IconMoon,
}[mode.value]));

const themeTitle = computed(() => `Apparence : ${THEME_LABELS[mode.value]} (cliquer pour changer)`);
</script>

<template>
  <div class="flex h-dvh flex-col overflow-hidden bg-bg">
    <header class="shrink-0 border-b border-line bg-panel">
      <div class="mx-auto flex h-14 max-w-6xl items-center gap-4 px-5">
        <!-- Identité -->
        <div class="flex min-w-0 items-center gap-2.5">
          <img src="/logo.png" alt="" class="h-7 w-7 rounded-md" />
          <span class="truncate text-sm font-semibold tracking-tight">{{ APP.name }}</span>
        </div>

        <!-- Navigation principale -->
        <nav class="ml-2 flex items-center gap-1 rounded-app bg-panel-soft p-1">
          <button
            v-for="item in NAV_ITEMS"
            :key="item.key"
            class="rounded-[0.5rem] px-3 py-1.5 text-sm font-medium transition-colors"
            :class="page === item.key
              ? 'bg-panel text-fg shadow-sm'
              : 'text-muted hover:text-fg'"
            @click="setPage(item.key)"
          >
            {{ item.label }}
          </button>
        </nav>

        <div class="ml-auto flex items-center gap-1">
          <button class="btn btn-ghost btn-icon" :title="themeTitle" @click="cycleTheme">
            <component :is="themeIcon" class="h-4.5 w-4.5" />
            <span class="sr-only">Changer l'apparence</span>
          </button>

          <button
            class="btn btn-ghost btn-icon"
            title="Ouvrir le dépôt GitHub"
            @click="openExternal(APP.githubUrl)"
          >
            <IconGitHub class="h-4.5 w-4.5" />
            <span class="sr-only">GitHub</span>
          </button>
        </div>
      </div>
    </header>

    <main class="min-h-0 flex-1 overflow-y-auto">
      <slot />
    </main>

    <footer class="shrink-0 border-t border-line bg-panel">
      <div class="mx-auto flex h-10 max-w-6xl items-center justify-between px-5 text-xs text-subtle">
        <span>Outil non affilié à Discord Inc. — à utiliser à vos propres risques.</span>
        <button class="transition-colors hover:text-fg" @click="openExternal(APP.githubUrl)">
          github.com/{{ APP.author }}
        </button>
      </div>
    </footer>
  </div>
</template>
