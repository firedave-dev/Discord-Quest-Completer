<script setup lang="ts">
import MainLayout from './components/MainLayout.vue';
import { Pages, useGlobalState } from './composables/app-state';
import HomeView from './pages/HomeView.vue';
import RotationView from './pages/RotationView.vue';
import JournalView from './pages/JournalView.vue';

const { page } = useGlobalState();
</script>

<template>
  <MainLayout>
    <!-- v-show conserve l'etat des pages (liste, jeu lance, rotation en cours) -->
    <HomeView v-show="page === Pages.HOME" />
    <RotationView v-show="page === Pages.ROTATION" />
    <JournalView v-show="page === Pages.JOURNAL" />
  </MainLayout>
</template>
