<script setup lang="ts">
import MainLayout from './components/MainLayout.vue';
import { Pages, useGlobalState } from './composables/app-state';
import HomeView from './pages/HomeView.vue';
import JournalView from './pages/JournalView.vue';

const { page } = useGlobalState();
</script>

<template>
  <MainLayout>
    <!-- v-show conserve l'etat de la page d'accueil (liste, jeu lance) -->
    <HomeView v-show="page === Pages.HOME" />
    <JournalView v-show="page === Pages.JOURNAL" />
  </MainLayout>
</template>
