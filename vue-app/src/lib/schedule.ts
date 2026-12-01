import { periodDates, type Period } from './academic';
import { t } from './i18n';

export type Weekday = 'Monday' | 'Tuesday' | 'Wednesday' | 'Thursday' | 'Friday' | 'Saturday' | 'Sunday';
export type ClassType = 't' | 'p' | 'tp';

export interface HourMinute {
  hour: number;
  min: number;
}

/** Something placed in a weekday column at a start and end time. */
export interface DayItem {
  weekday: Weekday;
  time_start: HourMinute;
  time_end: HourMinute;
}

/** A weekly class, as get_schedule returns it. */
export interface ScheduleItem extends DayItem {
  class: string;
  class_number: number;
  location: string;
  class_type: ClassType;
}

/** "Teórica", "Prática"… in the current language. */
export const classTypeLabel = (type: ClassType) => t(`class.${type}`);

/** ISO weekday numbers (Mon=1 … Sun=7). */
export const WEEKDAY_INDEX: Record<Weekday, number> = {
  Monday: 1,
  Tuesday: 2,
  Wednesday: 3,
  Thursday: 4,
  Friday: 5,
  Saturday: 6,
  Sunday: 7,
};

/** `Date#getDay` uses Sun=0, so it is remapped onto the ISO numbering above. */
export const isoDay = (date: Date) => (date.getDay() === 0 ? 7 : date.getDay());

/** The weekday name for a date. */
export const weekdayFromDate = (date: Date): Weekday =>
  (Object.keys(WEEKDAY_INDEX) as Weekday[])[isoDay(date) - 1];

/** The Monday of `date`'s week, at local midnight. */
export const startOfWeek = (date: Date): Date => {
  const monday = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  monday.setDate(monday.getDate() - (isoDay(monday) - 1));
  return monday;
};

/** The Monday of the week `offset` weeks from `date`'s week, at local midnight. */
export const weekStart = (date: Date, offset = 0): Date => {
  const monday = startOfWeek(date);
  monday.setDate(monday.getDate() + offset * 7);
  return monday;
};

/** The seven days from `monday` (inclusive), at local midnight. */
export const weekDates = (monday: Date): Date[] =>
  Array.from({ length: 7 }, (_, days) => {
    const date = new Date(monday);
    date.setDate(date.getDate() + days);
    return date;
  });

/**
 * When a class's weekly series starts and ends: from its first day on or after `today` in the
 * period (or the period's start, for a period not under way), until the end of the period's
 * last day in Lisbon. `until` is that moment (22:59:59 UTC is still that day in Lisbon, summer
 * or winter), the same whatever the computer's time zone.
 */
export const classSeries = (
  item: ScheduleItem,
  lectiveYear: string,
  period: Period,
  today = new Date(),
): { first: Date; until: Date } => {
  const { start, end } = periodDates(lectiveYear, period);
  const from = today >= start && today <= end ? today : start;
  const first = new Date(from.getFullYear(), from.getMonth(), from.getDate());
  first.setDate(first.getDate() + ((WEEKDAY_INDEX[item.weekday] - isoDay(first) + 7) % 7));
  const until = new Date(Date.UTC(end.getFullYear(), end.getMonth(), end.getDate(), 22, 59, 59));
  return { first, until };
};

const minutes = (hm: HourMinute) => hm.hour * 60 + hm.min;

/** Where an item sits within its day column: column `col` of `cols` side-by-side columns. */
export interface Placement {
  col: number;
  cols: number;
}

/**
 * Side-by-side placement for one day's items, so items at overlapping times (e.g. a
 * clash between two units, or a test during a class) both show instead of one covering
 * the other. Items that overlap, directly or through others, share a group; each takes
 * the first free column, and the group is split into as many columns as it needs.
 */
export function layoutDay<T extends DayItem>(items: T[]): Map<T, Placement> {
  const placements = new Map<T, Placement>();
  const sorted = [...items].sort((a, b) => minutes(a.time_start) - minutes(b.time_start));
  let group: T[] = [];
  let columnEnds: number[] = [];
  let groupEnd = -1;

  const closeGroup = () => {
    for (const item of group) placements.get(item)!.cols = columnEnds.length;
    group = [];
    columnEnds = [];
  };

  for (const item of sorted) {
    const start = minutes(item.time_start);
    if (start >= groupEnd) {
      closeGroup();
      groupEnd = start;
    }
    let col = columnEnds.findIndex((end) => end <= start);
    if (col === -1) col = columnEnds.push(0) - 1;
    columnEnds[col] = minutes(item.time_end);
    groupEnd = Math.max(groupEnd, columnEnds[col]);
    placements.set(item, { col, cols: 1 });
    group.push(item);
  }
  closeGroup();
  return placements;
}


/** The days the grid shows: Monday to Friday, plus a weekend day when it has items. */
export const scheduleDays = (items: Pick<DayItem, 'weekday'>[]): { key: Weekday; label: string }[] =>
  (Object.keys(WEEKDAY_INDEX) as Weekday[])
    .filter((day) => WEEKDAY_INDEX[day] <= 5 || items.some((i) => i.weekday === day))
    .map((key) => ({ key, label: t(`weekday.${key}`) }));
