<script setup lang="ts">
import { computed } from 'vue';
import { Pages, useGlobalState } from '@/composables/app-state';
import { ThemeMode, useTheme } from '@/composables/use-theme';
import { LANGUAGES, useI18n } from '@/i18n';
import { APP } from '@/constants/constants';
import { openExternal } from '@/utils/open-external';
import IconGitHub from './IconGitHub.vue';
import IconSun from './IconSun.vue';
import IconMoon from './IconMoon.vue';
import IconMonitor from './IconMonitor.vue';

const { page, setPage } = useGlobalState();
const { mode, cycleTheme } = useTheme();
const { t, language } = useI18n();

const NAV_ITEMS = [Pages.HOME, Pages.ROTATION, Pages.LOG] as const;

const themeIcon = computed(() => ({
  [ThemeMode.SYSTEM]: IconMonitor,
  [ThemeMode.LIGHT]: IconSun,
  [ThemeMode.DARK]: IconMoon,
}[mode.value]));

const themeTitle = computed(() => t.value.layout.appearance(t.value.theme[mode.value]));
</script>

<template>
  <div class="flex h-dvh flex-col overflow-hidden bg-bg">
    <header class="shrink-0 border-b border-line bg-panel">
      <div class="mx-auto flex h-14 max-w-6xl items-center gap-4 px-5">
        <!-- Logo and name -->
        <div class="flex min-w-0 items-center gap-2.5">
          <img src="/logo.png" alt="" class="h-7 w-7 rounded-md" />
          <span class="truncate text-sm font-semibold tracking-tight">{{ APP.name }}</span>
        </div>

        <!-- Pages -->
        <nav class="ml-2 flex items-center gap-1 rounded-app bg-panel-soft p-1">
          <button
            v-for="item in NAV_ITEMS"
            :key="item"
            class="rounded-[0.5rem] px-3 py-1.5 text-sm font-medium transition-colors"
            :class="page === item
              ? 'bg-panel text-fg shadow-sm'
              : 'text-muted hover:text-fg'"
            @click="setPage(item)"
          >
            {{ t.nav[item] }}
          </button>
        </nav>

        <div class="ml-auto flex items-center gap-1">
          <!-- Language -->
          <div
            class="mr-1 flex items-center rounded-app bg-panel-soft p-1"
            role="group"
            :aria-label="t.layout.language"
          >
            <button
              v-for="option in LANGUAGES"
              :key="option.code"
              class="rounded-[0.5rem] px-2 py-1 text-xs font-semibold uppercase transition-colors"
              :class="language === option.code
                ? 'bg-panel text-fg shadow-sm'
                : 'text-muted hover:text-fg'"
              :title="option.name"
              :aria-pressed="language === option.code"
              @click="language = option.code"
            >
              {{ option.code }}
            </button>
          </div>

          <button class="btn btn-ghost btn-icon" :title="themeTitle" @click="cycleTheme">
            <component :is="themeIcon" class="h-4.5 w-4.5" />
            <span class="sr-only">{{ t.layout.changeAppearance }}</span>
          </button>

          <button
            class="btn btn-ghost btn-icon"
            :title="t.layout.openGitHub"
            @click="openExternal(APP.repositoryUrl)"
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
      <div class="mx-auto flex h-10 max-w-6xl items-center justify-between gap-4 px-5 text-xs text-subtle">
        <span class="truncate">{{ t.layout.disclaimer }}</span>
        <button class="shrink-0 transition-colors hover:text-fg" @click="openExternal(APP.githubUrl)">
          github.com/{{ APP.author }}
        </button>
      </div>
    </footer>
  </div>
</template>
