import { ref, shallowRef } from 'vue';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

/*
 * Checks the GitHub releases for a newer FLIP once per launch (see plugins.updater in
 * tauri.conf.json). Nothing is installed until the user agrees: then the update is
 * downloaded, its signature checked by the plugin, installed, and the app restarted.
 */

export type UpdateState = 'idle' | 'available' | 'installing' | 'failed';

// shallowRef: Update keeps its id in a private field, which a reactive proxy can't reach
const update = shallowRef<Update | null>(null);
const state = ref<UpdateState>('idle');
/** Download progress, 0 to 1, or null while the size is unknown. */
const progress = ref<number | null>(null);

let checked = false;

/** Looks for an update. A failed check (offline, GitHub down) is not worth telling the user. */
const checkForUpdate = async () => {
  if (checked) return;
  checked = true;
  try {
    update.value = await check();
    if (update.value) state.value = 'available';
  } catch (e) {
    console.error('Error checking for updates:', e);
  }
};

const install = async () => {
  if (!update.value || state.value === 'installing') return;
  state.value = 'installing';
  progress.value = null;
  let total = 0;
  let received = 0;
  try {
    await update.value.downloadAndInstall((event) => {
      if (event.event === 'Started') {
        total = event.data.contentLength ?? 0;
      } else if (event.event === 'Progress') {
        received += event.data.chunkLength;
        if (total > 0) progress.value = Math.min(received / total, 1);
      }
    });
    // On Windows the installer closes the app itself, so this only runs on macOS and Linux
    await relaunch();
  } catch (e) {
    console.error('Error installing update:', e);
    state.value = 'failed';
  }
};

const dismiss = () => {
  state.value = 'idle';
};

export function useUpdater() {
  return { update, state, progress, checkForUpdate, install, dismiss };
}

/** For tests: forget the last check. */
export function resetUpdater() {
  update.value = null;
  state.value = 'idle';
  progress.value = null;
  checked = false;
}
