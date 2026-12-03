<template>
  <div class="space-y-4">
    <SettingsSection
      :title="t('settings.appearance')"
      :icon="Palette"
    >
      <ChoiceGroup
        :model-value="theme"
        :legend="t('settings.theme')"
        :options="THEME_OPTIONS"
        @update:model-value="setTheme"
      />
      <ChoiceGroup
        class="mt-4"
        :model-value="language"
        :legend="t('settings.language')"
        :options="LANGUAGE_OPTIONS"
        @update:model-value="setLanguage"
      />
    </SettingsSection>

    <SettingsSection
      :title="t('settings.preloadTitle')"
      :icon="Files"
    >
      <p class="text-slate-500 mb-3">
        {{ t('settings.preloadHelp') }}
      </p>
      <ChoiceGroup
        :model-value="preload"
        :legend="t('settings.preload')"
        :options="PRELOAD_OPTIONS"
        @update:model-value="setPreload"
      />
    </SettingsSection>

    <SettingsSection
      :title="t('settings.downloads')"
      :icon="FolderDown"
    >
      <div class="flex flex-col sm:flex-row sm:items-center gap-3">
        <div class="min-w-0 flex-1">
          <p class="text-slate-500">
            {{ t('settings.downloadsHelp') }}
          </p>
          <p
            v-if="loadingFolder"
            class="mt-1 h-4 w-48 rounded bg-slate-200 animate-pulse"
          />
          <p
            v-else-if="folder"
            class="mt-1 font-medium text-slate-900 break-all"
            data-testid="download-folder"
          >
            {{ folder }}
          </p>
          <p
            v-else
            class="mt-1 text-slate-700"
            data-testid="download-folder"
          >
            {{ t('settings.downloadsUnset') }}
          </p>
        </div>
        <button
          type="button"
          :class="BUTTON"
          :disabled="loadingFolder || choosing"
          data-testid="change-folder"
          @click="changeFolder"
        >
          {{ folder ? t('settings.changeFolder') : t('settings.chooseFolder') }}
        </button>
      </div>
    </SettingsSection>

    <SettingsSection
      :title="t('settings.savedLogin')"
      :icon="KeyRound"
    >
      <div class="flex flex-col sm:flex-row sm:items-center gap-3">
        <p
          v-if="loadingLogin"
          class="flex-1 h-4 w-48 rounded bg-slate-200 animate-pulse"
        />
        <p
          v-else-if="savedLogin"
          class="min-w-0 flex-1 text-slate-700"
          data-testid="saved-login"
        >
          {{ savedLoginText[0] }}<strong class="text-slate-900">{{ savedLogin }}</strong>{{ savedLoginText[1] }}
        </p>
        <p
          v-else
          class="min-w-0 flex-1 text-slate-500"
          data-testid="saved-login"
        >
          {{ t('settings.savedLoginNone') }}
        </p>
        <button
          v-if="savedLogin"
          type="button"
          :class="BUTTON"
          :disabled="forgetting"
          data-testid="forget-login"
          @click="forgetLogin"
        >
          {{ t('settings.forget') }}
        </button>
      </div>
    </SettingsSection>

    <SettingsSection
      :title="t('settings.cache')"
      :icon="Database"
    >
      <div class="flex flex-col sm:flex-row sm:items-center gap-3">
        <p class="min-w-0 flex-1 text-slate-500">
          {{ t('settings.cacheHelp') }}
        </p>
        <button
          type="button"
          :class="BUTTON"
          :disabled="clearing"
          data-testid="clear-cache"
          @click="clearCache"
        >
          {{ t('settings.clearCache') }}
        </button>
      </div>
    </SettingsSection>

    <SettingsSection
      :title="t('settings.updates')"
      :icon="RefreshCw"
    >
      <div class="flex flex-col sm:flex-row sm:items-center gap-3">
        <div class="min-w-0 flex-1">
          <p
            class="font-medium text-slate-900"
            data-testid="app-version"
          >
            {{ version ? t('settings.version', { version }) : 'FLIP' }}
          </p>
          <p
            :class="['mt-1', updateFailed ? 'text-red-700' : 'text-slate-500']"
            data-testid="update-status"
          >
            {{ updateStatus }}
          </p>
        </div>
        <button
          v-if="updateState === 'available' || updateState === 'installFailed'"
          type="button"
          :class="PRIMARY_BUTTON"
          data-testid="install-update"
          @click="install"
        >
          {{ updateState === 'installFailed' ? t('common.retry') : t('update.install') }}
        </button>
        <button
          v-else-if="updateState !== 'installing'"
          type="button"
          :class="BUTTON"
          :disabled="updateState === 'checking'"
          data-testid="check-update"
          @click="checkNow"
        >
          {{ updateState === 'checking' ? t('update.checking') : t('update.check') }}
        </button>
      </div>
    </SettingsSection>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, type Component } from 'vue';
import { Database, Files, FolderDown, KeyRound, Monitor, Moon, Palette, RefreshCw, Sun } from 'lucide-vue-next';
import { invoke } from '@tauri-apps/api/core';
import { getVersion } from '@tauri-apps/api/app';
import ChoiceGroup from './ChoiceGroup.vue';
import SettingsSection from './SettingsSection.vue';
import { usePreload, type PreloadChoice } from '../composables/usePreload';
import { useToast } from '../composables/useToast';
import { useTheme, type ThemeChoice } from '../composables/useTheme';
import { useUpdater } from '../composables/useUpdater';
import { BUTTON, PRIMARY_BUTTON } from '../lib/buttons';
import { t, translateError, useLanguage, type LanguageChoice } from '../lib/i18n';

const { success, error } = useToast();

// Appearance
const { theme, setTheme } = useTheme();

const THEME_OPTIONS = computed<{ value: ThemeChoice; label: string; icon: Component }[]>(() => [
  { value: 'light', label: t('settings.themeLight'), icon: Sun },
  { value: 'dark', label: t('settings.themeDark'), icon: Moon },
  { value: 'system', label: t('settings.system'), icon: Monitor },
]);

// Each language is named in itself, so it can be found whatever the current one is
const { language, setLanguage } = useLanguage();

const LANGUAGE_OPTIONS = computed<{ value: LanguageChoice; label: string; icon?: Component }[]>(() => [
  { value: 'pt', label: 'Português' },
  { value: 'en', label: 'English' },
  { value: 'system', label: t('settings.system'), icon: Monitor },
]);

// Course files
const { preload, setPreload } = usePreload();

const PRELOAD_OPTIONS = computed<{ value: PreloadChoice; label: string }[]>(() => [
  { value: 'period', label: t('settings.preloadPeriod') },
  { value: 'all', label: t('settings.preloadAll') },
  { value: 'none', label: t('settings.preloadNone') },
]);

// Downloads
const folder = ref<string | null>(null);
const loadingFolder = ref(true);
const choosing = ref(false);

// Updates: the installed version, and a way to update after putting the prompt off
const version = ref<string | null>(null);
const { update, state: updateState, progress, checkNow, install } = useUpdater();

const updateFailed = computed(() => ['checkFailed', 'installFailed'].includes(updateState.value));

const updateStatus = computed(() => {
  switch (updateState.value) {
    case 'checking':
      return t('update.checking');
    case 'upToDate':
      return t('update.upToDate');
    case 'checkFailed':
      return t('update.checkFailed');
    case 'available':
      return t('update.available', { version: update.value?.version ?? '' });
    case 'installing':
      return progress.value === null
        ? t('update.installing')
        : t('update.downloading', { percent: Math.round(progress.value * 100) });
    case 'installFailed':
      return t('update.failed');
    default:
      return t('update.hintCheck');
  }
});

onMounted(async () => {
  loadSavedLogin();
  getVersion()
    .then((v) => (version.value = v))
    .catch((e) => console.error('Error reading the app version:', e));
  try {
    folder.value = await invoke<string | null>('get_download_dir');
  } catch (e) {
    console.error('Error reading download folder:', e);
  } finally {
    loadingFolder.value = false;
  }
});

const changeFolder = async () => {
  choosing.value = true;
  try {
    const chosen = await invoke<string | null>('change_download_dir');
    if (chosen) {
      folder.value = chosen;
      success(t('settings.folderChanged'));
    }
  } catch (e) {
    console.error('Error changing download folder:', e);
    error(translateError(e));
  } finally {
    choosing.value = false;
  }
};

// Saved login
const savedLogin = ref<string | null>(null);
const loadingLogin = ref(true);
const forgetting = ref(false);

// The sentence around the username, which is shown in bold
const savedLoginText = computed(() => t('settings.savedLoginIs').split('{name}'));

const loadSavedLogin = async () => {
  try {
    savedLogin.value = await invoke<string | null>('saved_login');
  } catch (e) {
    console.error('Error reading saved login:', e);
  } finally {
    loadingLogin.value = false;
  }
};

const forgetLogin = async () => {
  forgetting.value = true;
  try {
    await invoke('forget_login');
    savedLogin.value = null;
    success(t('settings.forgotten'));
  } catch (e) {
    console.error('Error forgetting login:', e);
    error(t('settings.forgetFailed'));
  } finally {
    forgetting.value = false;
  }
};

// Cache
const clearing = ref(false);

const clearCache = async () => {
  clearing.value = true;
  try {
    await invoke('reset_cache');
    success(t('settings.cacheCleared'));
  } catch (e) {
    console.error('Error resetting cache:', e);
    error(t('settings.cacheFailed'));
  } finally {
    clearing.value = false;
  }
};
</script>
