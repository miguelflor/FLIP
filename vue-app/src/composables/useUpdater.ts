import { ref, shallowRef } from 'vue';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

/*
 * Checks the GitHub releases for a newer FLIP once per launch (see plugins.updater in
 * tauri.conf.json), and again whenever the user asks in Settings. Nothing is installed
 * until the user agrees: then the update is downloaded, its signature checked by the
 * plugin, installed, and the app restarted.
 */

export type UpdateState =
  | 'idle' // not checked yet, or the launch check failed quietly
  | 'checking'
  | 'upToDate'
  | 'checkFailed'
  | 'available'
  | 'installing'
  | 'installFailed';

// shallowRef: Update keeps its id in a private field, which a reactive proxy can't reach
const update = shallowRef<Update | null>(null);
const state = ref<UpdateState>('idle');
/** Download progress, 0 to 1, or null while the size is unknown. */
const progress = ref<number | null>(null);
/** The user put the prompt off ("Later"); the update stays available in Settings. */
const promptDismissed = ref(false);

let checkedOnLaunch = false;

const runCheck = async (manual: boolean) => {
  if (state.value === 'checking' || state.value === 'installing') return;
  state.value = 'checking';
  try {
    update.value = await check();
    state.value = update.value ? 'available' : 'upToDate';
  } catch (e) {
    console.error('Error checking for updates:', e);
    // Failing on launch (offline, GitHub down) is not worth telling the user about
    state.value = manual ? 'checkFailed' : 'idle';
  }
};

/** The launch check, once per run. */
const checkOnLaunch = async () => {
  if (checkedOnLaunch) return;
  checkedOnLaunch = true;
  await runCheck(false);
};

/** A check the user asked for, which reports failures. */
const checkNow = () => runCheck(true);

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
    state.value = 'installFailed';
  }
};

const dismissPrompt = () => {
  promptDismissed.value = true;
};

export function useUpdater() {
  return { update, state, progress, promptDismissed, checkOnLaunch, checkNow, install, dismissPrompt };
}

/** For tests: forget the last check. */
export function resetUpdater() {
  update.value = null;
  state.value = 'idle';
  progress.value = null;
  promptDismissed.value = false;
  checkedOnLaunch = false;
}
