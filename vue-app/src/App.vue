<script setup lang="ts">
import { RouterView } from 'vue-router'
import ToastList from './components/ToastList.vue'
import UpdatePrompt from './components/UpdatePrompt.vue'
</script>

<template>
  <ToastList />
  <UpdatePrompt />
  <RouterView />
</template>
