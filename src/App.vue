<script setup lang="ts">
import MainLayout from './components/MainLayout.vue';
import { Pages, useGlobalState } from './composables/app-state';
import HomeView from './pages/HomeView.vue';
import RotationView from './pages/RotationView.vue';
import LogView from './pages/LogView.vue';

const { page } = useGlobalState();
</script>

<template>
  <MainLayout>
    <!-- v-show hides the pages without destroying them: nothing is lost when switching. -->
    <HomeView v-show="page === Pages.HOME" />
    <RotationView v-show="page === Pages.ROTATION" />
    <LogView v-show="page === Pages.LOG" />
  </MainLayout>
</template>
