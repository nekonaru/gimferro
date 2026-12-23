<script lang="ts">
  import { api } from '../api';
  import { t } from '../i18n';
  import { notify } from '../stores';
  import type { AppSettings } from '../types';
  import Icon from '../components/Icon.svelte';

  let {
    settings,
    onSettingsChange,
    version,
    dataRoot,
  }: {
    settings: AppSettings;
    onSettingsChange: (settings: AppSettings) => void;
    version: string;
    dataRoot: string;
  } = $props();

  // svelte-ignore state_referenced_locally
  const initial = settings;
  let local = $state<AppSettings>({ ...initial });

  async function update(patch: Partial<AppSettings>) {
    local = { ...local, ...patch };
    try {
      const saved = await api.saveSettings(local);
      onSettingsChange(saved);
      notify('ok', $t('settings.saved'));
    } catch (error) {
      notify('error', String(error));
    }
  }

  function numberValue(event: Event, fallback: number): number {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    return Number.isFinite(value) ? value : fallback;
  }
</script>

<div class="page">
  <header class="page-head">
    <div>
      <h1>{$t('settings.title')}</h1>
      <p class="muted">{$t('nav.settings')} GimFerro</p>
    </div>
  </header>

  <div class="grid">
    <section class="card stack">
      <h2>{$t('settings.language')} & {$t('settings.theme')}</h2>
      <div class="field">
        <label for="set-language">{$t('settings.language')}</label>
        <select id="set-language" class="select" value={local.ui_language} onchange={(event) => update({ ui_language: event.currentTarget.value as AppSettings['ui_language'] })}>
          <option value="id">Bahasa Indonesia</option>
          <option value="en">English</option>
        </select>
      </div>
      <div class="field">
        <label for="set-theme">{$t('settings.theme')}</label>
        <select id="set-theme" class="select" value={local.theme} onchange={(event) => update({ theme: event.currentTarget.value as AppSettings['theme'] })}>
          <option value="dark">{$t('settings.dark')}</option>
          <option value="light">{$t('settings.light')}</option>
        </select>
      </div>
      <label class="check">
        <input type="checkbox" checked={local.minimize_to_tray} onchange={(event) => update({ minimize_to_tray: event.currentTarget.checked })} />
        {$t('settings.tray')}
      </label>
      <p class="muted small">{$t('settings.tray_hint')}</p>
    </section>

    <section class="card stack">
      <h2>{$t('nav.collection')}</h2>
      <div class="field">
        <label for="set-retention">{$t('settings.retention')}</label>
        <input id="set-retention" class="input" type="number" min="1" max="200" value={local.backup_retention} onchange={(event) => update({ backup_retention: numberValue(event, 20) })} />
      </div>
      <div class="field">
        <label for="set-font">{$t('settings.font_scale')}</label>
        <input id="set-font" class="input" type="number" min="90" max="150" step="5" value={local.font_scale_percent} onchange={(event) => update({ font_scale_percent: numberValue(event, 100) })} />
      </div>
      <div class="field">
        <label for="set-low">{$t('settings.low_space')}</label>
        <input id="set-low" class="input" type="number" min="0" value={local.low_space_threshold_gb} onchange={(event) => update({ low_space_threshold_gb: numberValue(event, 100) })} />
      </div>
      <div class="field">
        <label for="set-goal">{$t('settings.weekly_goal')}</label>
        <input id="set-goal" class="input" type="number" min="0" value={local.weekly_goal_minutes} onchange={(event) => update({ weekly_goal_minutes: numberValue(event, 0) })} />
      </div>
      <label class="check">
        <input type="checkbox" checked={local.high_contrast} onchange={(event) => update({ high_contrast: event.currentTarget.checked })} />
        {$t('settings.contrast')}
      </label>
    </section>

    <section class="card stack">
      <h2>{$t('settings.data_folder')}</h2>
      <div class="path mono">{dataRoot}</div>
      <p class="muted small">{$t('settings.portable_hint')}</p>

      <h2 class="sub">{$t('settings.about')}</h2>
      <div class="about">
        <div><span class="muted small">{$t('settings.version')}</span><strong class="mono">{version}</strong></div>
        <div><span class="muted small">{$t('settings.author')}</span><strong>Nicolas Dwi Dharma</strong></div>
        <div><span class="muted small">{$t('settings.license')}</span><strong>MIT</strong></div>
        <div>
          <span class="muted small">GitHub</span>
          <strong><a href="https://github.com/nekonaru/gimferro" target="_blank" rel="noreferrer">nekonaru/gimferro <Icon name="external" size={12} /></a></strong>
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  h1 {
    font-size: 22px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 10px;
    align-items: start;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 500;
  }
  .path {
    padding: 9px 10px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    font-size: 12.5px;
    word-break: break-all;
  }
  .sub {
    margin-top: 6px;
  }
  .about {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .about > div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    border-bottom: 1px solid var(--line-soft);
    padding-bottom: 6px;
  }
  .about a {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
