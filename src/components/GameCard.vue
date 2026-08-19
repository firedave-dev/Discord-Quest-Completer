<script setup lang="ts">
import IconPlay from './IconPlay.vue';

const props = defineProps<{
  title: string;
  description?: string;
  imageUrl?: string;
  launchId?: string;
}>();

const emit = defineEmits(['launch']);

function launchGame() {
  emit('launch', props.launchId);
}
</script>

<template>
  <article class="card overflow-hidden transition-colors hover:border-line-strong">
    <div class="relative h-40 bg-panel-soft">
      <img v-if="imageUrl" :src="imageUrl" alt="" class="h-full w-full object-cover" />
      <div v-else class="flex h-full w-full items-center justify-center text-sm text-subtle">
        Aucune image
      </div>
    </div>

    <div class="p-4">
      <h3 class="text-sm font-semibold">{{ title }}</h3>
      <p v-if="description" class="mt-1 text-sm text-muted">{{ description }}</p>

      <button class="btn btn-primary mt-4 w-full" @click="launchGame">
        <IconPlay class="h-3 w-3" />
        Lancer
      </button>
    </div>
  </article>
</template>
