<template>
  <!-- A live region, so screen readers announce toasts as they appear -->
  <div
    class="fixed top-4 right-4 z-50"
    aria-live="polite"
  >
    <transition-group
      name="slide-fade"
      tag="div"
    >
      <div
        v-for="toast in toasts"
        :key="toast.id"
        :role="toast.type === 'error' ? 'alert' : 'status'"
        :class="[
          'mb-2 max-w-sm w-full shadow-lg rounded-lg overflow-hidden transform transition-all duration-300 bg-white border',
          toast.type === 'error'
            ? 'border-red-200 text-red-800'
            : 'border-green-200 text-green-800'
        ]"
      >
        <!-- Tint sits on an opaque bg-white so it stays readable when the tint is translucent (dark theme) -->
        <div :class="['p-4 flex items-center gap-3', toast.type === 'error' ? 'bg-red-50' : 'bg-green-50']">
          <CheckCircle
            v-if="toast.type === 'success'"
            class="h-5 w-5 text-green-600 shrink-0"
          />
          <XCircle
            v-else
            class="h-5 w-5 text-red-600 shrink-0"
          />
          <ClipLinkText
            class="flex-1 text-sm font-medium"
            :text="toast.message"
          />
          <button
            :class="[
              'shrink-0 p-1 rounded-full transition-colors',
              toast.type === 'error'
                ? 'hover:bg-red-100 text-red-600 hover:text-red-700'
                : 'hover:bg-green-100 text-green-600 hover:text-green-700'
            ]"
            :aria-label="t('toast.close')"
            @click="dismiss(toast.id)"
          >
            <X class="h-4 w-4" />
          </button>
        </div>
        <!-- Progress bar -->
        <div :class="['h-1 w-full', toast.type === 'error' ? 'bg-red-100' : 'bg-green-100']">
          <div
            :class="[
              'h-full origin-left toast-progress',
              toast.type === 'error' ? 'bg-red-500' : 'bg-green-500'
            ]"
            :style="{ animationDuration: `${toast.duration}ms` }"
          />
        </div>
      </div>
    </transition-group>
  </div>
</template>

<script setup lang="ts">
import { CheckCircle, XCircle, X } from 'lucide-vue-next';
import ClipLinkText from './ClipLinkText.vue';
import { useToast } from '../composables/useToast';
import { t } from '../lib/i18n';

// Lifecycle (auto-dismiss timers) is owned by useToast; this component only renders.
const { toasts, dismiss } = useToast();
</script>

<style scoped>
@keyframes toast-progress {
  from { transform: scaleX(1); }
  to { transform: scaleX(0); }
}

.toast-progress {
  animation-name: toast-progress;
  animation-timing-function: linear;
  animation-fill-mode: forwards;
}

.slide-fade-enter-active {
  transition: all 0.3s ease-out;
}

.slide-fade-leave-active {
  transition: all 0.3s cubic-bezier(1, 0.5, 0.8, 1);
}

.slide-fade-enter-from {
  transform: translateX(100%);
  opacity: 0;
}

.slide-fade-leave-to {
  transform: translateX(100%);
  opacity: 0;
}
</style>
