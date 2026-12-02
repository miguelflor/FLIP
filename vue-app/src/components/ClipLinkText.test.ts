import { beforeEach, describe, expect, it, vi } from 'vitest';
import { mount } from '@vue/test-utils';
import { invoke } from '@tauri-apps/api/core';
import ClipLinkText from './ClipLinkText.vue';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

describe('ClipLinkText', () => {
  beforeEach(() => vi.mocked(invoke).mockReset());

  it("opens CLIP when its address is clicked, keeping the rest as text", async () => {
    const w = mount(ClipLinkText, { props: { text: 'Fill it in at clip.fct.unl.pt, then sign in again.' } });
    expect(w.text()).toBe('Fill it in at clip.fct.unl.pt, then sign in again.');
    const link = w.get('button');
    expect(link.text()).toBe('clip.fct.unl.pt');
    await link.trigger('click');
    expect(invoke).toHaveBeenCalledWith('open_clip');
  });

  it('shows text without the address as plain text', () => {
    const w = mount(ClipLinkText, { props: { text: 'Wrong identifier or password' } });
    expect(w.find('button').exists()).toBe(false);
    expect(w.text()).toBe('Wrong identifier or password');
  });
});
