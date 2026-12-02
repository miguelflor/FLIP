<template>
  <span>
    <template
      v-for="(part, i) in parts"
      :key="i"
    >
      <button
        v-if="part === CLIP_HOST"
        type="button"
        class="underline font-semibold cursor-pointer"
        @click="openClip"
      >{{ part }}</button>
      <template v-else>{{ part }}</template>
    </template>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { translateError } from '../lib/i18n';
import { useToast } from '../composables/useToast';

/** Text, such as an error message, where each mention of CLIP's address opens it in the browser. */
const props = defineProps<{ text: string }>();

const CLIP_HOST = 'clip.fct.unl.pt';

// The capture group keeps the address itself in the split parts
const parts = computed(() => props.text.split(/(clip\.fct\.unl\.pt)/).filter(Boolean));

async function openClip() {
  try {
    await invoke('open_clip');
  } catch (e) {
    useToast().error(translateError(e));
  }
}
</script>
