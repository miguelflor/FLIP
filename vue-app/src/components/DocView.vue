<template>
  <div
    id="pdfs"
    class="bg-white rounded-xl shadow-sm border border-slate-200 overflow-hidden"
  >
    <div class="flex items-center justify-between gap-3 px-4 py-3 border-b border-slate-100">
      <div class="flex items-center gap-2 min-w-0">
        <FolderOpen class="w-5 h-5 text-slate-500 shrink-0" />
        <h3 class="text-lg font-bold text-slate-900 truncate">
          {{ t('files.title') }}
        </h3>
      </div>
      <button
        :disabled="loading"
        :title="t('common.refresh')"
        class="shrink-0 p-2 bg-white border border-slate-200 text-slate-600 rounded-md hover:shadow-sm transition-all hover:bg-slate-50 disabled:opacity-50"
        @click="refreshChairs"
      >
        <RefreshCw :class="['w-3.5 h-3.5', { 'animate-spin': loading }]" />
      </button>
    </div>

    <div class="p-4 space-y-2 text-sm">
      <input
        v-if="hasAnyChairs && !loading && !error"
        v-model="query"
        type="search"
        :placeholder="t('files.search')"
        :aria-label="t('files.searchLabel')"
        class="w-full px-3 py-1.5 text-sm bg-white border border-slate-200 rounded-md outline-none focus:border-brand-500"
      >
      <!-- Loading state -->
      <div
        v-if="loading"
        class="animate-pulse space-y-3"
      >
        <div
          v-for="width in SKELETON_WIDTHS"
          :key="width"
          class="flex items-center"
        >
          <div class="h-4 w-4 bg-gray-200 rounded mr-2" />
          <div
            class="h-4 bg-gray-200 rounded"
            :style="{ width: `${width}%` }"
          />
        </div>
      </div>
      <!-- Error state -->
      <div
        v-else-if="error"
        class="text-red-500 py-2"
      >
        <p><ClipLinkText :text="error" /></p>
        <button
          class="text-brand-700 hover:underline mt-1"
          @click="refreshChairs"
        >
          {{ t('common.retry') }}
        </button>
      </div>
      <!-- Data state -->
      <div
        v-else-if="hasAnyChairs"
        class="space-y-4"
      >
        <div 
          v-for="[periodKey, cs] in Object.entries(chairs)" 
          :key="periodKey"
        >
          <div v-if="cs.length > 0">
            <h4 class="font-medium text-gray-700 mb-2">
              {{ getPeriodName(periodKey) }}
            </h4>
            <ul class="space-y-2 pl-2">
              <ChairItem
                v-for="chair in cs"
                :key="`${chair.href}#${listingsVersion}`"
                :chair="chair"
                :query="query"
                :preload="preloads(periodKey, period)"
              />
            </ul>
          </div>
        </div>
      </div>
      <!-- Empty state -->
      <div
        v-else
        class="text-gray-500 py-6 text-center"
      >
        <p>{{ t('files.noUnits') }}</p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, toRef } from 'vue';
import { FolderOpen, RefreshCw } from 'lucide-vue-next';
import ChairItem from './ChairItem.vue';
import ClipLinkText from './ClipLinkText.vue';
import { PeriodType } from '../lib/clipVars';
import { useClipQuery } from '../composables/useClipQuery';
import { forgetCourseFiles } from '../composables/useCourseFiles';
import { usePreload } from '../composables/usePreload';
import { t, translateError } from '../lib/i18n';
import type { Period } from '../lib/academic';

const props = defineProps<{
  studentId: string | null;
  year: string | null;
  /** The selected period, whose units' files load ahead of time (see usePreload). */
  period: string | null;
}>();

interface ChairData {
  href: string;
  text: string;
}

type ChairsByPeriod = Record<string, ChairData[]>;

interface ChairsResponse {
  success: boolean;
  chairs?: {
    s1: ChairData[];
    s2: ChairData[];
    t1: ChairData[];
    t2: ChairData[];
  };
  error?: string;
}

const query = ref('');
const { preloads } = usePreload();

// Bumped on refresh to remount the units, so they list their files anew.
const listingsVersion = ref(0);
const refreshChairs = () => {
  forgetCourseFiles();
  listingsVersion.value++;
  refreshUnits();
};

// Fixed widths so the skeleton bars don't jitter on every re-render.
const SKELETON_WIDTHS = [72, 88, 64, 81, 69];

const {
  data: response,
  loading,
  error: queryError,
  refresh: refreshUnits,
} = useClipQuery<ChairsResponse>(
  'get_chairs',
  toRef(props, 'studentId'),
  toRef(props, 'year'),
  { noStudentMessage: () => t('files.selectStudent') },
);

// Convert from Rust naming (s1, s2, t1, t2) to the period keys used in the UI.
const chairs = computed<ChairsByPeriod>(() => {
  const res = response.value;
  if (!res?.success || !res.chairs) return {};
  return {
    [PeriodType.S + '1']: res.chairs.s1 ?? [],
    [PeriodType.S + '2']: res.chairs.s2 ?? [],
    [PeriodType.T + '1']: res.chairs.t1 ?? [],
    [PeriodType.T + '2']: res.chairs.t2 ?? [],
  };
});

// The backend reports failures in-band, so surface those alongside transport errors.
const error = computed(() => {
  if (queryError.value) return queryError.value;
  const res = response.value;
  if (res && !res.success) return res.error ? translateError(res.error) : t('files.unitsFailed');
  return null;
});

const hasAnyChairs = computed(() =>
  Object.values(chairs.value).some(cs => cs.length > 0),
);

const getPeriodName = (periodKey: string) =>
  ['s1', 's2', 't1', 't2'].includes(periodKey) ? t(`period.${periodKey as Period}`) : periodKey;
</script>
