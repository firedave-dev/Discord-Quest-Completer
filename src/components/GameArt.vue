<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import type { Game } from '@/types/types';

/**
 * Official artwork of a game, downloaded from Discord.
 *
 * If the image does not exist or cannot be downloaded, the next one is tried:
 * cover, then icon, then the first letter of the name.
 */
const props = withDefaults(defineProps<{
    game: Game;
    /** Width of the downloaded image, in pixels. Discord only accepts powers of two. */
    resolution?: 128 | 256;
}>(), { resolution: 128 });

const sources = computed(() => {
    const { id, icon_hash: icon, cover_image_hash: cover } = props.game;
    return [cover, icon]
        .filter(Boolean)
        .map(name => `https://cdn.discordapp.com/app-icons/${id}/${name}.png?size=${props.resolution}`);
});

/** Number of images that failed so far. */
const failures = ref(0);
watch(sources, () => { failures.value = 0; });

const source = computed(() => sources.value[failures.value]);

/** First letter or digit of the name: "//Todo: today" gives "T". */
const initial = computed(() => props.game.name.match(/[\p{L}\p{N}]/u)?.[0].toUpperCase() ?? '?');
</script>

<template>
    <span class="flex shrink-0 items-center justify-center overflow-hidden rounded-lg bg-brand-soft font-semibold text-brand">
        <!-- The name of the game is always written next to the image, hence the empty `alt`. -->
        <img
            v-if="source"
            :key="source"
            :src="source"
            alt=""
            loading="lazy"
            draggable="false"
            class="h-full w-full object-cover"
            @error="failures++"
        />
        <template v-else>{{ initial }}</template>
    </span>
</template>
