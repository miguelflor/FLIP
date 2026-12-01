import { describe, expect, it } from 'vitest';
import { testsInWeek, type Test } from './tests';

const test = (over: Partial<Test> = {}): Test => ({
  unit: 'Redes',
  name: '1º Teste',
  date: '2026-03-04',
  time: '18:30',
  rooms: ['Ed 2: 127'],
  enrolled: true,
  ...over,
});

const monday = new Date(2026, 2, 2);

describe('testsInWeek', () => {
  it('places a test on its weekday, in a one-hour slot', () => {
    expect(testsInWeek([test()], monday)).toEqual([{
      kind: 'test',
      test: test(),
      weekday: 'Wednesday',
      time_start: { hour: 18, min: 30 },
      time_end: { hour: 19, min: 30 },
    }]);
  });

  it('keeps only tests from Monday up to the next Monday', () => {
    const tests = [
      test({ date: '2026-03-01' }), // Sunday before
      test({ date: '2026-03-02' }), // Monday
      test({ date: '2026-03-08' }), // Sunday after
      test({ date: '2026-03-09' }), // next Monday
    ];
    expect(testsInWeek(tests, monday).map((event) => event.test.date)).toEqual([
      '2026-03-02', '2026-03-08',
    ]);
  });

  it('ignores a test without a usable time', () => {
    expect(testsInWeek([test({ time: '' })], monday)).toEqual([]);
    expect(testsInWeek([test({ time: '25:00' })], monday)).toEqual([]);
  });
});
