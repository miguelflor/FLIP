import { beforeEach, describe, expect, it, vi } from 'vitest';
import { flushPromises, mount } from '@vue/test-utils';
import { invoke } from '@tauri-apps/api/core';
import ScheduleCard from './ScheduleCard.vue';
import { useStudent } from '../composables/useStudent';
import { currentLectiveYear, currentPeriod } from '../lib/academic';
import { weekStart, type ScheduleItem } from '../lib/schedule';
import { storage } from '../lib/storage';
import type { Test } from '../lib/tests';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

const item = (over: Partial<ScheduleItem> = {}): ScheduleItem => ({
  weekday: 'Monday',
  time_start: { hour: 9, min: 0 },
  time_end: { hour: 11, min: 0 },
  class: 'Redes',
  class_number: 1,
  location: 'Ed 2: 127',
  class_type: 't',
  ...over,
});

const test = (over: Partial<Test> = {}): Test => ({
  unit: 'Análise',
  name: 'Exame',
  date: weekStart(new Date()).toLocaleDateString('sv'),
  time: '10:00',
  rooms: ['Ed 2: 127'],
  enrolled: true,
  ...over,
});

/** Props matching the period CLIP considers current, where tests are available. */
const currentPeriodProps = () => {
  const endYear = currentLectiveYear();
  return {
    studentId: '123',
    year: `${Number(endYear) - 1}/${endYear.slice(2)}`,
    period: currentPeriod(),
  };
};

const mountWith = async (
  schedule: ScheduleItem[],
  tests: Test[] = [],
  props = { studentId: '123', year: '2025/26', period: 's2' },
) => {
  vi.mocked(invoke).mockImplementation(async (cmd, args) => {
    if (cmd === 'get_schedule') return schedule;
    if (cmd === 'get_tests') return tests;
    if (cmd === 'save_download') return `/home/ana/Downloads/${(args as { name: string }).name}`;
  });
  const wrapper = mount(ScheduleCard, {
    props,
    attachTo: document.body,
  });
  await flushPromises();
  return wrapper;
};

beforeEach(() => {
  storage.remove('showScheduleTests');
  storage.remove('showScheduleClasses');
});

describe('ScheduleCard calendar export', () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    useStudent().startSession('session-1', { 'Ana Silva': '123' });
  });

  it('saves the whole schedule as one .ics file', async () => {
    const wrapper = await mountWith([item(), item({ weekday: 'Tuesday', class: 'Cálculo' })]);

    await wrapper.get('button[title="Exportar horário para o calendário (.ics)"]').trigger('click');
    await flushPromises();

    const call = vi.mocked(invoke).mock.calls.find(([c]) => c === 'save_download');
    const { name, data } = call![1] as { name: string; data: number[] };
    expect(name).toBe('horario-2026-s2.ics');
    const ics = new TextDecoder().decode(new Uint8Array(data));
    expect(ics.match(/BEGIN:VEVENT/g)).toHaveLength(2);
    expect(ics).toContain('SUMMARY:Cálculo');
    wrapper.unmount();
  });

  it('opens Google Calendar for one class with a recurrence that ends with the period', async () => {
    const open = vi.spyOn(window, 'open').mockReturnValue(null);
    const wrapper = await mountWith([item()]);

    await wrapper.get('button[title="Exportar para Google Calendar"]').trigger('click');

    const url = new URL(open.mock.calls[0][0] as string);
    expect(url.searchParams.get('recur')).toBe('RRULE:FREQ=WEEKLY;UNTIL=20260707T225959Z');
    expect(url.searchParams.get('dates')).toMatch(/^\d{8}T090000\/\d{8}T110000$/);
    expect(url.searchParams.get('ctz')).toBe('Europe/Lisbon');
    expect(url.searchParams.get('details')).toBe('Teórica 1');
    wrapper.unmount();
  });
});

describe('ScheduleCard grid', () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    useStudent().startSession('session-1', { 'Ana Silva': '123' });
  });

  const events = (wrapper: Awaited<ReturnType<typeof mountWith>>) =>
    wrapper.findAll('[title^="Redes"], [title^="Cálculo"], [title^="Sábado"]');

  it('shows clashing classes side by side instead of one over the other', async () => {
    const wrapper = await mountWith([
      item(),
      item({ class: 'Cálculo', time_start: { hour: 10, min: 0 }, time_end: { hour: 12, min: 0 } }),
    ]);
    const [a, b] = events(wrapper).map((e) => (e.element as HTMLElement).style);
    expect(a.width).toBe('calc(50% - 8px)');
    expect(b.width).toBe('calc(50% - 8px)');
    expect(a.left).not.toBe(b.left);
    wrapper.unmount();
  });

  it('adds a Saturday column only when there are Saturday classes', async () => {
    let wrapper = await mountWith([item()]);
    expect(wrapper.text()).not.toContain('Sábado');
    wrapper.unmount();

    wrapper = await mountWith([item(), item({ weekday: 'Saturday', class: 'Sábado lab' })]);
    expect(wrapper.text()).toContain('Sábado');
    expect(wrapper.text()).toContain('Sábado lab');
    wrapper.unmount();
  });

  it('shows the per-class export button to keyboard users, and does not pretend classes are clickable', async () => {
    const wrapper = await mountWith([item()]);
    const [event] = events(wrapper);
    expect(event.classes()).not.toContain('cursor-pointer');
    expect(event.get('button').classes()).toContain('focus-visible:opacity-100');
    wrapper.unmount();
  });
});

describe('ScheduleCard tests and weeks', () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    useStudent().startSession('session-1', { 'Ana Silva': '123' });
  });

  it('shows the week’s tests and exams, and hides them with the toggle', async () => {
    const wrapper = await mountWith([item()], [test()], currentPeriodProps());
    expect(wrapper.text()).toContain('Análise');

    await wrapper.get('[data-testid="show-tests"]').setValue(false);
    expect(wrapper.text()).not.toContain('Análise');
    wrapper.unmount();
  });

  it('hides the classes with their own toggle, leaving only the tests', async () => {
    const wrapper = await mountWith([item()], [test()], currentPeriodProps());

    await wrapper.get('[data-testid="show-classes"]').setValue(false);

    expect(wrapper.text()).not.toContain('Redes');
    expect(wrapper.text()).not.toContain('Teórica');
    expect(wrapper.text()).toContain('Análise');
    wrapper.unmount();
  });

  it('keeps the classes hidden across a remount', async () => {
    let wrapper = await mountWith([item()], [test()], currentPeriodProps());
    await wrapper.get('[data-testid="show-classes"]').setValue(false);
    wrapper.unmount();

    wrapper = await mountWith([item()], [test()], currentPeriodProps());
    expect(wrapper.text()).not.toContain('Redes');
    wrapper.unmount();
  });

  it('lays a test beside an overlapping class', async () => {
    const wrapper = await mountWith(
      [item({ time_start: { hour: 10, min: 0 }, time_end: { hour: 12, min: 0 } })],
      [test()],
      currentPeriodProps(),
    );
    const [clash] = wrapper.findAll('[title^="Redes"]');
    const [exam] = wrapper.findAll('[title^="Análise"]');
    expect((clash.element as HTMLElement).style.width).toBe('calc(50% - 8px)');
    expect((exam.element as HTMLElement).style.width).toBe('calc(50% - 8px)');
    wrapper.unmount();
  });

  it('moves to the next week and back to this one, keeping the classes', async () => {
    const wrapper = await mountWith([item()], [test()], currentPeriodProps());
    const label = () => wrapper.get('[data-testid="week-label"]').text();
    const initial = label();

    await wrapper.get('button[title="Semana seguinte"]').trigger('click');
    expect(label()).not.toBe(initial);
    expect(wrapper.text()).not.toContain('Análise');
    expect(wrapper.text()).toContain('Redes');

    await wrapper.get('button[title="Esta semana"]').trigger('click');
    expect(label()).toBe(initial);
    expect(wrapper.text()).toContain('Análise');
    wrapper.unmount();
  });

  it('hides classes outside the selected semester and says so', async () => {
    // 2024/25's first semester starts on Monday 2 Sep 2024, so the week before is outside it.
    const wrapper = await mountWith([item()], [], { studentId: '123', year: '2024/25', period: 's1' });
    expect(wrapper.text()).toContain('Redes');

    await wrapper.get('button[title="Semana anterior"]').trigger('click');

    expect(wrapper.text()).not.toContain('Redes');
    expect(wrapper.get('[data-testid="empty-week"]').text()).toContain('Sem aulas');
    wrapper.unmount();
  });

  it('shows a message instead of an empty grid when both toggles are off', async () => {
    const wrapper = await mountWith([item()], [test()], currentPeriodProps());

    await wrapper.get('[data-testid="show-classes"]').setValue(false);
    await wrapper.get('[data-testid="show-tests"]').setValue(false);

    expect(wrapper.get('[data-testid="empty-week"]').text()).toContain('ocultos');
    wrapper.unmount();
  });

  it('returns to the first week when the year or period changes', async () => {
    const wrapper = await mountWith([item()], [], currentPeriodProps());
    const firstWeekButton = () => wrapper.get('button[title="Esta semana"]');
    expect(firstWeekButton().attributes('disabled')).toBeDefined();

    await wrapper.get('button[title="Semana seguinte"]').trigger('click');
    expect(firstWeekButton().attributes('disabled')).toBeUndefined();

    await wrapper.setProps({ period: currentPeriod() === 's1' ? 's2' : 's1' });
    await flushPromises();

    expect(firstWeekButton().attributes('disabled')).toBeDefined();
    wrapper.unmount();
  });
});

describe('ScheduleCard test details', () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    useStudent().startSession('session-1', { 'Ana Silva': '123' });
  });

  it('shows only the start time in a test hover, since CLIP gives no end time', async () => {
    const wrapper = await mountWith([], [test()], currentPeriodProps());
    const [exam] = wrapper.findAll('[title^="Análise"]');

    expect(exam.attributes('title')).toContain('Início: 10:00');
    expect(exam.attributes('title')).not.toContain('11:00');
    wrapper.unmount();
  });

  it('marks a test the student is not enrolled in, and its dashed slot', async () => {
    const wrapper = await mountWith([], [test({ enrolled: false })], currentPeriodProps());
    const [exam] = wrapper.findAll('[title^="Análise"]');

    expect(exam.classes()).toContain('outline-dashed');
    expect(exam.attributes('title')).toContain('Por inscrever');
    wrapper.unmount();
  });
});
