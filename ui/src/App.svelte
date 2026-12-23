<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { api } from './lib/api';
  import { language, setLanguage, t } from './lib/i18n';
  import { dismissToast, notify, toasts } from './lib/stores';
  import type { AppSettings, Bootstrap, Game } from './lib/types';
  import Icon from './lib/components/Icon.svelte';
  import Logo from './lib/components/Logo.svelte';
  import CommandPalette from './lib/components/CommandPalette.svelte';
  import GameEditor from './lib/components/GameEditor.svelte';
  import MiniPlayer from './lib/components/MiniPlayer.svelte';
  import Onboarding from './lib/components/Onboarding.svelte';
  import Beranda from './lib/pages/Beranda.svelte';
  import Koleksi from './lib/pages/Koleksi.svelte';
  import StoragePage from './lib/pages/StoragePage.svelte';
  import DataPage from './lib/pages/DataPage.svelte';
  import Pengaturan from './lib/pages/Pengaturan.svelte';

  let boot = $state<Bootstrap | null>(null);
  let page = $state('beranda');
  let refreshTick = $state(0);
  let paletteOpen = $state(false);
  let editorOpen = $state(false);
  let editing = $state<Game | null>(null);
  let ready = $state(false);

  // The mini player is the same frontend in a second window (label "mini").
  const isMini = (() => {
    try {
      return getCurrentWindow().label === 'mini';
    } catch {
      return new URLSearchParams(window.location.search).has('mini');
    }
  })();

  const nav = [
    { id: 'beranda', icon: 'home', key: 'nav.home' },
    { id: 'koleksi', icon: 'collection', key: 'nav.collection' },
    { id: 'storage', icon: 'storage', key: 'nav.storage' },
    { id: 'data', icon: 'data', key: 'nav.data' },
    { id: 'pengaturan', icon: 'settings', key: 'nav.settings' },
  ];

  onMount(() => {
    void init();
    const unlisten = listen<number>('game-session-ended', () => bump());
    const onKey = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        paletteOpen = !paletteOpen;
      } else if (event.ctrlKey && event.key >= '1' && event.key <= '5') {
        event.preventDefault();
        navigate(nav[Number(event.key) - 1].id);
      } else if (event.ctrlKey && event.key.toLowerCase() === 'n') {
        event.preventDefault();
        openEditor(null);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      void unlisten.then((off) => off());
      window.removeEventListener('keydown', onKey);
    };
  });

  async function init() {
    try {
      boot = await api.bootstrap();
      applySettings(boot.settings);
      ready = true;
    } catch (error) {
      notify('error', String(error));
    }
  }

  function applySettings(settings: AppSettings) {
    setLanguage(settings.ui_language);
    document.documentElement.dataset.theme = settings.theme;
    document.documentElement.dataset.contrast = settings.high_contrast ? 'high' : 'normal';
    document.documentElement.style.setProperty(
      '--font-scale',
      String(settings.font_scale_percent / 100),
    );
  }

  function updateSettings(settings: AppSettings) {
    if (boot) boot.settings = settings;
    applySettings(settings);
  }

  async function bump() {
    refreshTick += 1;
    if (!boot) return;
    try {
      boot.summaries = await api.storageSummaries();
      boot.storages = await api.listStorages();
    } catch {
      // A failed refresh must not block the action that just succeeded.
    }
  }

  function navigate(target: string) {
    page = target;
    paletteOpen = false;
  }

  function openEditor(game: Game | null) {
    editing = game;
    editorOpen = true;
    paletteOpen = false;
  }

  async function toggleTheme() {
    if (!boot) return;
    const theme = boot.settings.theme === 'dark' ? 'light' : 'dark';
    const saved = await api.saveSettings({ ...boot.settings, theme });
    updateSettings(saved);
  }

  async function toggleLanguage() {
    if (!boot) return;
    const next = boot.settings.ui_language === 'id' ? 'en' : 'id';
    const saved = await api.saveSettings({ ...boot.settings, ui_language: next });
    updateSettings(saved);
  }

  async function quickBackup() {
    try {
      await api.createBackup();
      notify('ok', $t('toast.backup'));
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function dismissOnboarding() {
    if (!boot) return;
    try {
      const saved = await api.saveSettings({ ...boot.settings, show_onboarding: false });
      updateSettings(saved);
    } catch (error) {
      notify('error', String(error));
    }
  }
</script>

{#if isMini}
  <MiniPlayer />
{:else if ready && boot}
  <div class="shell">
    <aside class="sidebar">
      <div class="brand">
        <Logo size={36} />
        <div class="brand-text">
          <strong>GimFerro</strong>
          <span class="muted small">{$t('app.tagline')}</span>
        </div>
      </div>

      <nav>
        {#each nav as item (item.id)}
          <button class={page === item.id ? 'nav-item active' : 'nav-item'} onclick={() => navigate(item.id)}>
            <Icon name={item.icon} size={17} />
            <span>{$t(item.key)}</span>
            <kbd class="kbd">{nav.indexOf(item) + 1}</kbd>
          </button>
        {/each}
      </nav>

      <div class="side-foot">
        <button class="btn btn-sm btn-ghost" onclick={toggleLanguage}>
          <Icon name="globe" size={14} />
          {boot.settings.ui_language === 'id' ? 'ID' : 'EN'}
        </button>
        <button class="btn btn-sm btn-ghost" onclick={toggleTheme} title={$t('settings.theme')}>
          <Icon name={boot.settings.theme === 'dark' ? 'moon' : 'sun'} size={14} />
        </button>
        <span class="muted small grow">v{boot.version}</span>
        <span class="chip"><span class="badge-dot"></span>{$t('app.offline')}</span>
      </div>
    </aside>

    <main>
      {#if page === 'beranda'}
        <Beranda summaries={boot.summaries} {refreshTick} onNavigate={navigate} onAddGame={() => openEditor(null)} />
      {:else if page === 'koleksi'}
        <Koleksi storages={boot.storages} {refreshTick} refresh={bump} />
      {:else if page === 'storage'}
        <StoragePage {refreshTick} refresh={bump} />
      {:else if page === 'data'}
        <DataPage {refreshTick} refresh={bump} />
      {:else}
        <Pengaturan
          settings={boot.settings}
          onSettingsChange={updateSettings}
          version={boot.version}
          dataRoot={boot.data_root}
        />
      {/if}
    </main>
  </div>
{:else}
  <div class="splash">
    <Logo size={64} />
    <p>{$t('common.loading')}</p>
  </div>
{/if}

{#if !isMini && paletteOpen}
  <CommandPalette
    onclose={() => (paletteOpen = false)}
    onNavigate={navigate}
    onAddGame={() => openEditor(null)}
    onOpenGame={openEditor}
    onBackup={quickBackup}
    onToggleTheme={toggleTheme}
    onToggleLanguage={toggleLanguage}
  />
{/if}

{#if !isMini && editorOpen}
  <GameEditor game={editing} storages={boot?.storages ?? []} onclose={() => (editorOpen = false)} onsaved={bump} />
{/if}

{#if !isMini && ready && boot && boot.settings.show_onboarding}
  <Onboarding
    onclose={dismissOnboarding}
    onimport={() => {
      void dismissOnboarding();
      navigate('data');
    }}
  />
{/if}

<div class="toasts" aria-live="polite">
  {#each $toasts as toast (toast.id)}
    <button class="toast {toast.kind}" onclick={() => dismissToast(toast.id)}>
      {toast.text}
    </button>
  {/each}
</div>

<style>
  .shell {
    display: flex;
    height: 100%;
  }
  .sidebar {
    width: 236px;
    flex-shrink: 0;
    border-right: 1px solid var(--line);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    padding: 14px 10px;
    gap: 14px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 2px 8px;
  }
  .brand-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .brand-text strong {
    font-size: 16px;
    letter-spacing: -0.02em;
  }
  .brand-text span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border: none;
    background: none;
    border-radius: var(--radius-sm);
    color: var(--text-dim);
    font-weight: 550;
    text-align: left;
  }
  .nav-item:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .nav-item.active {
    background: var(--accent-soft);
    color: var(--accent);
  }
  .nav-item .kbd {
    margin-left: auto;
    opacity: 0.55;
  }
  .side-foot {
    margin-top: auto;
    display: flex;
    align-items: center;
    gap: 4px;
    flex-wrap: wrap;
    padding: 0 4px;
  }
  main {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 20px 22px 40px;
  }
  .splash {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    color: var(--muted);
  }
  .toasts {
    position: fixed;
    right: 16px;
    bottom: 16px;
    display: flex;
    flex-direction: column;
    gap: 7px;
    z-index: 100;
    max-width: 380px;
  }
  .toast {
    text-align: left;
    padding: 9px 13px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--line);
    background: var(--surface-2);
    color: var(--text);
    box-shadow: var(--shadow);
    font-weight: 500;
  }
  .toast.ok {
    border-color: color-mix(in srgb, var(--accent) 45%, var(--line));
    color: var(--accent);
  }
  .toast.error {
    border-color: color-mix(in srgb, var(--danger) 45%, var(--line));
    color: var(--danger);
  }
</style>
