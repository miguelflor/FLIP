import { beforeEach, describe, expect, it, vi } from 'vitest';
import { flushPromises, mount } from '@vue/test-utils';
import UpdatePrompt from './UpdatePrompt.vue';
import { resetUpdater } from '../composables/useUpdater';

const { check, relaunch } = vi.hoisted(() => ({ check: vi.fn(), relaunch: vi.fn() }));
vi.mock('@tauri-apps/plugin-updater', () => ({ check }));
vi.mock('@tauri-apps/plugin-process', () => ({ relaunch }));

// Like the real Update, it keeps state in a private field, which breaks behind a Vue proxy
class FakeUpdate {
  #rid = 1;
  version = '0.4.0';
  private readonly run: () => Promise<void>;
  constructor(run: () => Promise<void>) {
    this.run = run;
  }
  downloadAndInstall = vi.fn(function (this: FakeUpdate) {
    void this.#rid;
    return this.run();
  });
}

const fakeUpdate = (run = () => Promise.resolve()) => new FakeUpdate(run);

describe('UpdatePrompt', () => {
  beforeEach(() => {
    resetUpdater();
    check.mockReset();
    relaunch.mockReset();
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('shows nothing when FLIP is up to date or the check fails', async () => {
    check.mockResolvedValueOnce(null);
    expect(mount(UpdatePrompt).text()).toBe('');

    resetUpdater();
    check.mockRejectedValueOnce(new Error('offline'));
    const wrapper = mount(UpdatePrompt);
    await flushPromises();
    expect(wrapper.text()).toBe('');
  });

  it('installs and restarts only once the user agrees', async () => {
    const update = fakeUpdate();
    check.mockResolvedValue(update);
    const wrapper = mount(UpdatePrompt);
    await flushPromises();

    expect(wrapper.text()).toContain('Está disponível o FLIP 0.4.0');
    expect(update.downloadAndInstall).not.toHaveBeenCalled();

    await wrapper.get('button').trigger('click');
    await flushPromises();
    expect(update.downloadAndInstall).toHaveBeenCalledOnce();
    expect(relaunch).toHaveBeenCalledOnce();
  });

  it('can be put off, and offers a retry when the install fails', async () => {
    check.mockResolvedValue(fakeUpdate(() => Promise.reject(new Error('bad signature'))));
    const wrapper = mount(UpdatePrompt);
    await flushPromises();

    await wrapper.get('button').trigger('click');
    await flushPromises();
    expect(wrapper.text()).toContain('Não foi possível instalar a atualização.');
    expect(wrapper.get('button').text()).toBe('Tentar novamente');
    expect(relaunch).not.toHaveBeenCalled();

    await wrapper.findAll('button')[1]!.trigger('click');
    expect(wrapper.text()).toBe('');
  });
});
