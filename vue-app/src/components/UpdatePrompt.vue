<template>
  <transition name="slide-up">
    <div
      v-if="visible && update"
      class="fixed bottom-4 right-4 z-50 max-w-sm w-[calc(100%-2rem)] bg-white rounded-xl shadow-lg border border-slate-200 overflow-hidden text-sm"
      role="status"
      aria-live="polite"
    >
      <div class="flex items-start gap-3 p-4">
        <div class="shrink-0 w-9 h-9 rounded-full bg-brand-50 flex items-center justify-center">
          <Download class="w-5 h-5 text-brand-700" />
        </div>
        <div class="flex-1 min-w-0">
          <p class="font-semibold text-slate-900">
            {{ t('update.available', { version: update.version }) }}
          </p>
          <p
            v-if="state === 'installFailed'"
            class="mt-0.5 text-red-700"
          >
            {{ t('update.failed') }}
          </p>
          <p
            v-else-if="state === 'installing'"
            class="mt-0.5 text-slate-500"
          >
            {{ installingText }}
          </p>
          <p
            v-else
            class="mt-0.5 text-slate-500"
          >
            {{ t('update.hint') }}
          </p>
          <div
            v-if="state !== 'installing'"
            class="mt-3 flex flex-wrap gap-2"
          >
            <button
              type="button"
              :class="PRIMARY_BUTTON"
              @click="install"
            >
              {{ state === 'installFailed' ? t('common.retry') : t('update.install') }}
            </button>
            <button
              type="button"
              :class="BUTTON"
              @click="dismissPrompt"
            >
              {{ t('update.later') }}
            </button>
          </div>
        </div>
      </div>
      <!-- Download progress, along the bottom edge like the toasts' timer -->
      <div
        v-if="state === 'installing'"
        class="h-1 w-full bg-brand-100"
      >
        <div
          class="h-full bg-brand-600 origin-left transition-transform"
          :class="{ 'animate-pulse': progress === null }"
          :style="{ transform: `scaleX(${progress ?? 1})` }"
        />
      </div>
    </div>
  </transition>
</template>

<script setup lang="ts">
import { computed, onMounted } from 'vue';
import { Download } from 'lucide-vue-next';
import { useUpdater } from '../composables/useUpdater';
import { BUTTON, PRIMARY_BUTTON } from '../lib/buttons';
import { t } from '../lib/i18n';

const { update, state, progress, promptDismissed, checkOnLaunch, install, dismissPrompt } = useUpdater();

// Once put off, the prompt stays away; Settings keeps offering the update
const visible = computed(
  () => !promptDismissed.value && ['available', 'installing', 'installFailed'].includes(state.value),
);

const installingText = computed(() =>
  progress.value === null
    ? t('update.installing')
    : t('update.downloading', { percent: Math.round(progress.value * 100) }),
);

onMounted(checkOnLaunch);
</script>

<style scoped>
.slide-up-enter-active,
.slide-up-leave-active {
  transition: all 0.3s ease-out;
}

.slide-up-enter-from,
.slide-up-leave-to {
  transform: translateY(1rem);
  opacity: 0;
}
</style>
