<template>
  <div
    class="bg-white rounded-xl shadow-sm border border-slate-200 overflow-hidden"
  >
    <!-- Header -->
    <div
      class="flex items-start justify-between gap-3 px-4 py-3 border-b border-slate-100"
    >
      <div class="min-w-0">
        <div class="flex items-center gap-2">
          <Calendar class="w-5 h-5 text-slate-500 shrink-0" />
          <h3 class="text-lg font-bold text-slate-900 whitespace-nowrap">
            {{ t('schedule.title') }}
          </h3>
        </div>
        <div class="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-slate-500 whitespace-nowrap">
          <template v-if="showClasses">
            <span class="flex items-center gap-1.5">
              <span class="w-2.5 h-2.5 rounded-sm bg-blue-400 inline-block" />{{ t('class.t') }}
            </span>
            <span class="flex items-center gap-1.5">
              <span class="w-2.5 h-2.5 rounded-sm bg-emerald-400 inline-block" />{{ t('class.p') }}
            </span>
            <span class="flex items-center gap-1.5">
              <span class="w-2.5 h-2.5 rounded-sm bg-violet-400 inline-block" />{{ t('class.tp') }}
            </span>
          </template>
          <span
            v-if="showTests && testsAvailable"
            class="flex items-center gap-1.5"
          >
            <span class="w-2.5 h-2.5 rounded-sm bg-amber-400 inline-block" />{{ t('schedule.tests') }}
          </span>
        </div>
      </div>
      <div class="flex items-center gap-2 shrink-0">
        <button
          :disabled="loading"
          :title="t('common.refresh')"
          class="flex items-center gap-1.5 p-2 xl:px-3 xl:py-1.5 bg-white border border-slate-200 text-slate-600 rounded-md hover:shadow-sm transition-all text-xs font-medium hover:bg-slate-50 disabled:opacity-50 whitespace-nowrap"
          @click="refreshSchedule"
        >
          <RefreshCw :class="['w-3.5 h-3.5', { 'animate-spin': loading }]" />
          <span class="hidden xl:inline">{{ t('common.refresh') }}</span>
        </button>
        <button
          :disabled="loading || !!error || !schedule.length"
          :title="t('schedule.exportIcs')"
          class="flex items-center gap-1.5 p-2 xl:px-3 xl:py-1.5 bg-white border border-slate-200 text-slate-600 rounded-md hover:shadow-sm transition-all text-xs font-medium hover:bg-slate-50 disabled:opacity-50 whitespace-nowrap"
          @click="exportIcs"
        >
          <CalendarArrowDown class="w-3.5 h-3.5" />
          <span class="hidden xl:inline">{{ t('schedule.calendar') }}</span>
        </button>
        <button
          :disabled="loading || !!error || !gridEvents.length"
          :title="t('schedule.exportPng')"
          class="flex items-center gap-1.5 p-2 xl:px-3 xl:py-1.5 bg-white border border-slate-200 text-slate-600 rounded-md hover:shadow-sm transition-all text-xs font-medium hover:bg-slate-50 disabled:opacity-50 whitespace-nowrap"
          @click="exportPng"
        >
          <ImageDown class="w-3.5 h-3.5" />
          <span class="hidden xl:inline">PNG</span>
        </button>
      </div>
    </div>

    <!-- Week navigation and test toggle -->
    <div class="flex flex-wrap items-center justify-between gap-3 px-4 py-2 border-b border-slate-100 text-xs">
      <div class="flex items-center gap-1">
        <button
          type="button"
          :title="t('schedule.previousWeek')"
          :class="BUTTON"
          @click="previousWeek"
        >
          <ChevronLeft class="w-4 h-4" />
        </button>
        <button
          type="button"
          :disabled="weekOffset === 0"
          :title="t('schedule.thisWeek')"
          :class="BUTTON"
          @click="thisWeek"
        >
          {{ t('schedule.thisWeek') }}
        </button>
        <button
          type="button"
          :title="t('schedule.nextWeek')"
          :class="BUTTON"
          @click="nextWeek"
        >
          <ChevronRight class="w-4 h-4" />
        </button>
        <span
          data-testid="week-label"
          class="ml-1 font-medium text-slate-600 whitespace-nowrap"
        >
          {{ weekLabel }}
        </span>
      </div>
      <div class="flex items-center gap-3">
        <label
          class="flex items-center gap-1.5 select-none font-medium cursor-pointer text-slate-600"
        >
          <input
            v-model="showClasses"
            data-testid="show-classes"
            type="checkbox"
            class="w-3.5 h-3.5 rounded border-slate-300 accent-brand-500"
          >
          {{ t('schedule.classes') }}
        </label>
        <label
          :title="testsAvailable ? t('schedule.tests') : t('schedule.testsUnavailable')"
          :class="[
            'flex items-center gap-1.5 select-none font-medium',
            testsAvailable ? 'cursor-pointer text-slate-600' : 'cursor-not-allowed opacity-50',
          ]"
        >
          <input
            v-model="showTests"
            data-testid="show-tests"
            type="checkbox"
            :disabled="!testsAvailable"
            class="w-3.5 h-3.5 rounded border-slate-300 accent-brand-500"
          >
          {{ t('schedule.tests') }}
        </label>
      </div>
    </div>

    <!-- Loading -->
    <div
      v-if="loading"
      class="flex justify-center py-16 text-slate-400 text-sm"
    >
      {{ t('schedule.loading') }}
    </div>

    <!-- Error -->
    <div
      v-else-if="error"
      class="text-center py-16 text-red-400 text-sm"
    >
      <ClipLinkText :text="error" />
    </div>

    <!-- Empty week -->
    <div
      v-else-if="!gridEvents.length"
      data-testid="empty-week"
      class="py-16 text-center text-slate-400 text-sm"
    >
      {{ emptyMessage }}
    </div>

    <!-- Calendar grid -->
    <div
      v-else
      ref="gridEl"
      class="flex pb-4 overflow-x-auto"
    >
      <!-- Time gutter -->
      <div
        class="flex-none w-12 border-r border-slate-100 bg-slate-50/60 shrink-0"
      >
        <div style="height: 48px" />
        <div
          :style="{ height: gridHeight + 'px' }"
          class="relative"
        >
          <div
            v-for="hour in hours"
            :key="hour"
            class="absolute right-2 text-[10px] text-slate-500 font-medium select-none"
            :style="{ top: toTop({ hour, min: 0 }) - 8 + 'px' }"
          >
            {{ String(hour).padStart(2, "0") }}:00
          </div>
        </div>
      </div>

      <!-- Day columns -->
      <div
        class="flex-1 grid"
        :style="{
          gridTemplateColumns: `repeat(${weekDays.length}, minmax(0, 1fr))`,
          minWidth: `${weekDays.length * 84}px`,
        }"
      >
        <div
          v-for="day in weekDays"
          :key="day.key"
          class="border-r border-slate-100 last:border-r-0"
        >
          <!-- Day header -->
          <div
            :class="[
              'h-12 flex flex-col items-center justify-center border-b border-slate-100 text-sm font-semibold leading-tight gap-0.5',
              isToday(day.key)
                ? 'text-brand-700 bg-brand-50/60 in-[.exporting]:text-slate-500 in-[.exporting]:bg-white'
                : 'text-slate-500 bg-white',
            ]"
          >
            <span class="flex items-center gap-1.5">
              {{ day.label }}
              <span
                v-if="isToday(day.key)"
                class="w-1.5 h-1.5 rounded-full bg-brand-500 inline-block in-[.exporting]:hidden"
              />
            </span>
            <span class="text-[10px] font-normal text-slate-400">{{ dayDate(day.key) }}</span>
          </div>

          <!-- Events area -->
          <div
            class="relative"
            :style="{ height: gridHeight + 'px' }"
          >
            <!-- Hour lines -->
            <div
              v-for="hour in hours"
              :key="hour"
              class="absolute w-full border-t border-slate-100"
              :style="{ top: toTop({ hour, min: 0 }) + 'px' }"
            />
            <!-- Half-hour lines -->
            <div
              v-for="hour in hours.slice(0, -1)"
              :key="'half-' + hour"
              class="absolute w-full border-t border-slate-50"
              :style="{ top: toTop({ hour, min: 30 }) + 'px' }"
            />

            <!-- Events -->
            <div
              v-for="event in getEventsForDay(day.key)"
              :key="eventKey(event)"
              :class="[
                'absolute rounded-md overflow-hidden transition-all hover:z-10 focus-within:z-10 hover:shadow-lg hover:brightness-95 group',
                eventStyle(event),
              ]"
              :style="{
                top: toTop(event.time_start) + 2 + 'px',
                height:
                  Math.max(toHeight(event.time_start, event.time_end) - 4, 24) +
                  'px',
                ...horizontalPlacement(event),
              }"
              :title="eventTitle(event)"
            >
              <div class="flex flex-col h-full px-2 py-1.5 overflow-hidden">
                <template v-if="event.kind === 'test'">
                  <span class="text-[11px] font-bold leading-tight truncate">{{ event.test.unit }}</span>
                  <span class="text-[10px] opacity-80 leading-tight truncate">{{ event.test.name }}</span>
                  <span
                    v-if="event.test.rooms.length"
                    class="mt-auto text-[10px] opacity-80 leading-tight truncate flex items-center gap-0.5"
                    :title="event.test.rooms.join('\n')"
                  >
                    <MapPin class="w-2.5 h-2.5 shrink-0" />{{ event.test.rooms.join(', ') }}
                  </span>
                </template>
                <template v-else>
                  <span class="text-[11px] font-bold leading-tight truncate">{{
                    event.class
                  }}</span>
                  <span class="text-[10px] opacity-80 leading-tight truncate">{{ event.class_type }}.{{ event.class_number }}</span>
                  <span
                    class="mt-auto text-[10px] opacity-80 leading-tight truncate flex items-center gap-0.5"
                  >
                    <MapPin class="w-2.5 h-2.5 shrink-0" />{{ event.location }}
                  </span>
                </template>
              </div>
              <!-- Export button on hover -->
              <button
                v-if="event.kind === 'class'"
                class="absolute top-1 right-1 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 transition-opacity p-0.5 rounded bg-white/60 hover:bg-white/90"
                :title="t('schedule.exportGoogle')"
                @click.stop="exportToGoogleCalendar(event)"
              >
                <img
                  src="/google-logo.svg"
                  alt="Google"
                  class="w-3 h-3"
                >
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, toRef, watch } from "vue";
import { Calendar, CalendarArrowDown, ChevronLeft, ChevronRight, ImageDown, MapPin, RefreshCw } from "lucide-vue-next";
import { toBlob } from "html-to-image";
import ClipLinkText from "./ClipLinkText.vue";
import { useClipQuery } from "../composables/useClipQuery";
import { useToast } from "../composables/useToast";
import { BUTTON } from "../lib/buttons";
import { isCancelled, saveDownload, savedMessage } from "../lib/downloads";
import { extractYearForRequest, isCurrentPeriod, periodDates, type Period } from "../lib/academic";
import { localStamp, scheduleToIcs, utcStamp } from "../lib/ics";
import { locale, t, translateError } from "../lib/i18n";
import {
  classTypeLabel,
  classSeries,
  layoutDay,
  scheduleDays,
  weekDates,
  weekStart,
  WEEKDAY_INDEX,
  type Placement,
  type ClassType,
  type HourMinute,
  type ScheduleItem,
  type Weekday,
} from "../lib/schedule";
import { testsInWeek, type Test, type TestEvent } from "../lib/tests";
import { storage } from "../lib/storage";

const props = defineProps<{
  studentId: string | null;
  year: string | null;
  period: string | null;
}>();

const HOUR_PX = 52;
const EXPORT_WIDTH = 960;

type ClassEvent = ScheduleItem & { kind: "class" };
type GridEvent = ClassEvent | TestEvent;

const {
  data: scheduleData,
  loading,
  error,
  refresh: refreshSchedule,
} = useClipQuery<ScheduleItem[]>(
  "get_schedule",
  toRef(props, "studentId"),
  toRef(props, "year"),
  { params: computed(() => ({ period: props.period })) },
);

const schedule = computed(() => scheduleData.value ?? []);

const now = ref(new Date());

const showTests = ref(storage.get("showScheduleTests") !== "false");
watch(showTests, (shown) => storage.set("showScheduleTests", shown ? null : "false"));

// Lets the student keep only the tests on screen, e.g. to find exam weeks quickly.
const showClasses = ref(storage.get("showScheduleClasses") !== "false");
watch(showClasses, (shown) => storage.set("showScheduleClasses", shown ? null : "false"));

// CLIP only lists the current semester's tests, so there is nothing to place otherwise.
const testsYear = computed(() =>
  isCurrentPeriod(props.year, props.period, now.value) ? props.year : null,
);
const testsAvailable = computed(() => testsYear.value !== null);

const { data: testsData } = useClipQuery<Test[]>(
  "get_tests",
  toRef(props, "studentId"),
  testsYear,
  { params: computed(() => ({ period: props.period })) },
);

const tests = computed(() => testsData.value ?? []);

// The selected semester's real dates, so classes can be hidden outside it and a past
// semester can be browsed from its own first week instead of today's.
const period = computed(() => {
  if (!props.year || !props.period) return null;
  return periodDates(extractYearForRequest(props.year), props.period as Period);
});

const weekOffset = ref(0);
watch([() => props.year, () => props.period], () => (weekOffset.value = 0));

const weekAnchor = computed(() =>
  period.value && !isCurrentPeriod(props.year, props.period, now.value)
    ? period.value.start
    : now.value,
);
const weekStartDate = computed(() => weekStart(weekAnchor.value, weekOffset.value));

const dateFor = (day: Weekday) => {
  const date = new Date(weekStartDate.value);
  date.setDate(date.getDate() + WEEKDAY_INDEX[day] - 1);
  return date;
};

const fmtDate = (date: Date, opts: Intl.DateTimeFormatOptions) =>
  date.toLocaleDateString(locale.value, opts).replace(".", "");

const dayDate = (day: Weekday) => fmtDate(dateFor(day), { day: "2-digit", month: "short" });

const weekLabel = computed(() => {
  const days = weekDates(weekStartDate.value);
  const opts: Intl.DateTimeFormatOptions = { day: "2-digit", month: "short" };
  return `${fmtDate(days[0], opts)} – ${fmtDate(days[6], opts)}`;
});

const previousWeek = () => weekOffset.value--;
const nextWeek = () => weekOffset.value++;
const thisWeek = () => (weekOffset.value = 0);

const testEvents = computed<TestEvent[]>(() =>
  showTests.value && testsAvailable.value
    ? testsInWeek(tests.value, weekStartDate.value)
    : [],
);

const classEvents = computed<GridEvent[]>(() => {
  if (!showClasses.value) return [];
  return schedule.value
    .filter((item) => {
      if (!period.value) return true;
      const date = dateFor(item.weekday);
      return date >= period.value.start && date <= period.value.end;
    })
    .map((item) => ({ ...item, kind: "class" }));
});

const gridEvents = computed<GridEvent[]>(() => [...classEvents.value, ...testEvents.value]);

const weekDays = computed(() => scheduleDays(gridEvents.value));

const emptyMessage = computed(() => {
  if (!showClasses.value && !showTests.value) return t("schedule.nothingEnabled");
  if (!showClasses.value) {
    return testsAvailable.value ? t("schedule.noTests") : t("schedule.noClasses");
  }
  if (!showTests.value || !testsAvailable.value) return t("schedule.noClasses");
  return t("schedule.noEvents");
});

const minHour = computed(() => {
  if (!gridEvents.value.length) return 8;
  return Math.max(7, Math.min(...gridEvents.value.map((i) => i.time_start.hour)));
});

const maxHour = computed(() => {
  if (!gridEvents.value.length) return 20;
  return Math.min(
    24,
    Math.max(...gridEvents.value.map((i) => i.time_end.hour)) + 1,
  );
});

const hours = computed(() => {
  const h: number[] = [];
  for (let i = minHour.value; i <= maxHour.value; i++) h.push(i);
  return h;
});

const gridHeight = computed(() => (maxHour.value - minHour.value) * HOUR_PX);

const toTop = (hm: HourMinute) =>
  ((hm.hour * 60 + hm.min - minHour.value * 60) / 60) * HOUR_PX;

const toHeight = (start: HourMinute, end: HourMinute) =>
  ((end.hour * 60 + end.min - (start.hour * 60 + start.min)) / 60) * HOUR_PX;

const formatTime = (hm: HourMinute) =>
  `${String(hm.hour).padStart(2, "0")}:${String(hm.min).padStart(2, "0")}`;

// Grouped and laid out once per schedule change rather than for each day column on
// every render.
const eventsByDay = computed(() => {
  const byDay = new Map<Weekday, GridEvent[]>();
  for (const day of weekDays.value) byDay.set(day.key, []);
  for (const event of gridEvents.value) {
    byDay.get(event.weekday)?.push(event);
  }
  return byDay;
});

const getEventsForDay = (day: Weekday) => eventsByDay.value.get(day) ?? [];

const placements = computed(() => {
  const all = new Map<GridEvent, Placement>();
  for (const items of eventsByDay.value.values()) {
    for (const [item, placement] of layoutDay(items)) all.set(item, placement);
  }
  return all;
});

/** Left edge and width within the day column, sharing it with any clashing item. */
const horizontalPlacement = (event: GridEvent) => {
  const { col, cols } = placements.value.get(event) ?? { col: 0, cols: 1 };
  return {
    left: `calc(${(col * 100) / cols}% + 4px)`,
    width: `calc(${100 / cols}% - 8px)`,
  };
};

const getTypeStyle = (type: ClassType) => {
  switch (type) {
    case "t":
      return "bg-blue-100 border-l-[3px] border-blue-400 text-blue-900";
    case "p":
      return "bg-emerald-100 border-l-[3px] border-emerald-400 text-emerald-900";
    case "tp":
      return "bg-violet-100 border-l-[3px] border-violet-400 text-violet-900";
    default:
      return "bg-slate-100 border-l-[3px] border-slate-400 text-slate-900";
  }
};

const eventStyle = (event: GridEvent) => {
  if (event.kind !== "test") return getTypeStyle(event.class_type);
  // The dashed bottom shows that CLIP gives a start time but no end time; a dashed
  // outline marks a test the student is not enrolled in, matching the tests list.
  return [
    "bg-amber-100 border-l-[3px] border-amber-400 text-amber-900 border-b-2 border-b-amber-400 [border-bottom-style:dashed]",
    event.test.enrolled ? "" : "outline-2 outline-dashed outline-amber-600",
  ].join(" ");
};

const eventKey = (event: GridEvent) =>
  event.kind === "test"
    ? `test-${event.test.unit}-${event.test.name}-${event.test.date}`
    : `${event.class}-${event.class_type}${event.class_number}-${formatTime(event.time_start)}`;

const eventTitle = (event: GridEvent) => {
  if (event.kind === "test") {
    const rooms = event.test.rooms.join(", ");
    const lines = [
      `${event.test.unit} · ${event.test.name}`,
      t("schedule.testStarts", { time: formatTime(event.time_start) }),
      rooms,
    ];
    if (!event.test.enrolled) lines.push(t("tests.notEnrolled"));
    return lines.filter(Boolean).join("\n");
  }
  return `${event.class} · ${event.class_type}.${event.class_number}\n${formatTime(event.time_start)} – ${formatTime(event.time_end)}\n${event.location}`;
};

/**
 * Today's date. Held in a ref rather than derived per render: a computed reading
 * `new Date()` would cache the first value forever, and this is a desktop app that
 * stays open across midnight, so the highlight is refreshed on a timer.
 */
let midnightTimer: number | undefined;

const scheduleMidnightRefresh = () => {
  const current = new Date();
  const midnight = new Date(current);
  midnight.setHours(24, 0, 0, 0);
  midnightTimer = window.setTimeout(() => {
    now.value = new Date();
    scheduleMidnightRefresh();
  }, midnight.getTime() - current.getTime());
};

onMounted(scheduleMidnightRefresh);
onUnmounted(() => clearTimeout(midnightTimer));

const isToday = (day: Weekday) =>
  dateFor(day).toLocaleDateString("sv") === now.value.toLocaleDateString("sv");

/** The schedule's lective year and period, once both are known. */
const series = computed(() =>
  props.year && props.period
    ? { year: extractYearForRequest(props.year), period: props.period as Period }
    : null,
);

/** Opens Google Calendar with one class as a weekly event, until the period ends. */
const exportToGoogleCalendar = (item: ScheduleItem) => {
  if (!series.value) return;
  const { first, until } = classSeries(item, series.value.year, series.value.period);
  // Class times are Lisbon times: given without "Z", ctz tells Google which zone they are in
  const url =
    `https://calendar.google.com/calendar/render?action=TEMPLATE` +
    `&text=${encodeURIComponent(item.class)}` +
    `&dates=${localStamp(first, item.time_start)}/${localStamp(first, item.time_end)}` +
    `&ctz=Europe/Lisbon` +
    `&details=${encodeURIComponent(`${classTypeLabel(item.class_type)} ${item.class_number}`)}` +
    `&location=${encodeURIComponent(item.location)}` +
    `&recur=${encodeURIComponent(`RRULE:FREQ=WEEKLY;UNTIL=${utcStamp(until)}`)}`;
  window.open(url, "_blank");
};

const { success: toastSuccess, error: toastError } = useToast();
const gridEl = ref<HTMLElement | null>(null);

const exportPng = async () => {
  const el = gridEl.value;
  if (!el) return;
  // Capture an offscreen copy laid out at a fixed width, so every export looks
  // the same and the visible grid never changes. `.exporting` hides the today
  // highlight (see the `in-[.exporting]` classes in the template).
  const stage = document.createElement("div");
  stage.className = "exporting";
  Object.assign(stage.style, { position: "fixed", left: "-10000px", top: "0" });
  const copy = el.cloneNode(true) as HTMLElement;
  copy.style.width = `${EXPORT_WIDTH}px`;
  stage.appendChild(copy);
  document.body.appendChild(stage);
  try {
    const blob = await toBlob(copy, {
      pixelRatio: 2,
      backgroundColor: getComputedStyle(el.parentElement!).backgroundColor,
    });
    if (!blob) throw new Error(t("schedule.emptyImage"));
    const name = `horario${props.year ? "-" + props.year.replace("/", "-") : ""}.png`;
    const path = await saveDownload(name, new Uint8Array(await blob.arrayBuffer()));
    toastSuccess(savedMessage(path));
  } catch (err) {
    if (isCancelled(err)) return;
    console.error("Error exporting schedule:", err);
    toastError(t("schedule.exportFailed", { error: translateError(err) }));
  } finally {
    stage.remove();
  }
};

/** Saves the whole schedule as one calendar file, for any calendar app to import. */
const exportIcs = async () => {
  if (!series.value) return;
  const { year, period } = series.value;
  try {
    const ics = scheduleToIcs(schedule.value, year, period);
    const path = await saveDownload(`horario-${year}-${period}.ics`, new TextEncoder().encode(ics));
    toastSuccess(savedMessage(path));
  } catch (err) {
    if (isCancelled(err)) return;
    console.error("Error exporting calendar:", err);
    toastError(t("schedule.icsFailed", { error: translateError(err) }));
  }
};
</script>
