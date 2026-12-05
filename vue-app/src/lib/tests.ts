import { weekdayFromDate, type DayItem, type HourMinute } from './schedule';

/** A test or exam from CLIP's "Testes de avaliação" page. */
export interface Test {
  unit: string;
  name: string;
  date: string; // YYYY-MM-DD
  time: string; // HH:MM
  rooms: string[];
  enrolled: boolean;
}

/** A test placed in a weekday column. CLIP gives no end time, so it takes a fixed slot. */
export interface TestEvent extends DayItem {
  kind: 'test';
  test: Test;
}

const SLOT_MINUTES = 60;

const parseDate = (value: string): Date | null => {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  if (!match) return null;
  const date = new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]));
  return Number.isNaN(date.getTime()) ? null : date;
};

const parseTime = (value: string): HourMinute | null => {
  const match = /^(\d{1,2}):(\d{2})$/.exec(value.trim());
  if (!match) return null;
  const hour = Number(match[1]);
  const min = Number(match[2]);
  return hour < 24 && min < 60 ? { hour, min } : null;
};

const endOfSlot = (start: HourMinute): HourMinute => {
  const total = Math.min(start.hour * 60 + start.min + SLOT_MINUTES, 24 * 60);
  return { hour: Math.floor(total / 60), min: total % 60 };
};

/** The tests and exams that fall in the week starting on Monday `weekStart`. */
export const testsInWeek = (tests: Test[], weekStart: Date): TestEvent[] => {
  const start = new Date(weekStart.getFullYear(), weekStart.getMonth(), weekStart.getDate());
  const end = new Date(start);
  end.setDate(end.getDate() + 7);

  return tests.flatMap((test): TestEvent[] => {
    const date = parseDate(test.date);
    const time_start = parseTime(test.time);
    if (!date || !time_start || date < start || date >= end) return [];
    return [{
      kind: 'test',
      test,
      weekday: weekdayFromDate(date),
      time_start,
      time_end: endOfSlot(time_start),
    }];
  });
};
