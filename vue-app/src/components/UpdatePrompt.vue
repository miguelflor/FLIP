<template>
  <div
    v-if="state !== 'idle' && update"
    class="fixed bottom-4 right-4 z-50 max-w-sm w-full shadow-lg rounded-lg border border-slate-200 bg-white p-4 text-sm"
    role="status"
    aria-live="polite"
  >
    <div class="flex items-start gap-3">
      <Download class="h-5 w-5 text-brand-700 shrink-0 mt-0.5" />
      <div class="flex-1 min-w-0">
        <p class="font-medium text-slate-900">
          {{ t('update.available', { version: update.version }) }}
        </p>
        <p
          v-if="state === 'installing'"
          class="mt-1 text-slate-500"
        >
          {{ progress === null ? t('update.installing') : t('update.downloading', { percent: Math.round(progress * 100) }) }}
        </p>
        <p
          v-else-if="state === 'failed'"
          class="mt-1 text-red-700"
        >
          {{ t('update.failed') }}
        </p>
        <p
          v-else
          class="mt-1 text-slate-500"
        >
          {{ t('update.hint') }}
        </p>
        <div
          v-if="state !== 'installing'"
          class="mt-3 flex gap-2"
        >
          <button
            class="px-3 py-1.5 cursor-pointer rounded-md bg-linear-to-r from-brand-700 to-brand-600 text-white font-medium hover:from-brand-800 hover:to-brand-700 transition-colors"
            @click="install"
          >
            {{ state === 'failed' ? t('common.retry') : t('update.install') }}
          </button>
          <button
            class="px-3 py-1.5 cursor-pointer rounded-md text-slate-600 hover:bg-slate-100 transition-colors"
            @click="dismiss"
          >
            {{ t('update.later') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue';
import { Download } from 'lucide-vue-next';
import { useUpdater } from '../composables/useUpdater';
import { t } from '../lib/i18n';

const { update, state, progress, checkForUpdate, install, dismiss } = useUpdater();

onMounted(checkForUpdate);
</script>
