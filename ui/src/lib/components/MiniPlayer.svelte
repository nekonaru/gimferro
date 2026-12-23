<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { api } from '../api';
  import { t } from '../i18n';
  import { notify } from '../stores';
  import type { Game, SessionInfo } from '../types';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';

  let sessions = $state<SessionInfo[]>([]);
  let pick = $state<Game | null>(null);
  let now = $state(Date.now());

  onMount(() => {
    void load();
    const tick = window.setInterval(() => (now = Date.now()), 1000);
    const sync = window.setInterval(() => void load(), 5000);
    const unlisten = listen('game-session-ended', () => void load());
    return () => {
      window.clearInterval(tick);
      window.clearInterval(sync);
      void unlisten.then((off) => off());
    };
  });

  async function load() {
    try {
      sessions = await api.activeSessions();
    } catch {
      sessions = [];
    }
  }

  function elapsed(startedAt: string): string {
    const seconds = Math.max(0, Math.floor((now - new Date(startedAt).getTime()) / 1000));
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const rest = seconds % 60;
    if (hours > 0) {
      return `${hours}:${String(minutes).padStart(2, '0')}:${String(rest).padStart(2, '0')}`;
    }
    return `${minutes}:${String(rest).padStart(2, '0')}`;
  }

  async function stop(session: SessionInfo) {
    try {
      await api.stopSession(session.session_id);
      await load();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function random() {
    try {
      const games = await api.listGames({ status: 'sudah_ada', sort: 'nama' });
      const candidates = games.filter((game) => !game.selesai_main);
      pick = candidates.length
        ? candidates[Math.floor(Math.random() * candidates.length)]
        : null;
      if (!pick) notify('info', $t('home.random_hint'));
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function launch() {
    if (!pick) return;
    try {
      await api.launchGame(pick.id);
      await load();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function openMain() {
    try {
      await api.focusMainWindow();
    } catch (error) {
      notify('error', String(error));
    }
  }
</script>

<div class="mini">
  <header>
    <Logo size={22} />
    <strong>GimFerro</strong>
    <span class="muted small">Mini</span>
    <span class="grow"></span>
    <button class="btn btn-ghost btn-icon" onclick={openMain} title={$t('mini.open_main')}>
      <Icon name="external" size={14} />
    </button>
  </header>

  <div class="body">
    {#if sessions.length === 0}
      <p class="muted small no-session">{$t('mini.no_session')}</p>
    {:else}
      {#each sessions as session (session.session_id)}
        <div class="session">
          <div class="grow">
            <strong class="ellipsis">{session.game_name}</strong>
            <div class="mono small muted">{elapsed(session.started_at)}</div>
          </div>
          <button class="btn btn-sm btn-danger" onclick={() => stop(session)}>
            <Icon name="stop" size={12} />
          </button>
        </div>
      {/each}
    {/if}

    <div class="pick">
      <button class="btn btn-sm" onclick={random}>
        <Icon name="gamepad" size={13} />
        {$t('mini.random')}
      </button>
      {#if pick}
        <span class="grow ellipsis small">{pick.nama}</span>
        <button class="btn btn-sm btn-primary" onclick={launch}>
          <Icon name="play" size={12} />
        </button>
      {/if}
    </div>
  </div>
</div>

<style>
  .mini {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg);
  }
  header {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 9px 11px;
    border-bottom: 1px solid var(--line);
    background: var(--surface);
  }
  .body {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px;
    overflow: auto;
  }
  .no-session {
    margin: auto;
    text-align: center;
  }
  .session {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }
  .pick {
    margin-top: auto;
    display: flex;
    align-items: center;
    gap: 7px;
    padding-top: 8px;
    border-top: 1px solid var(--line-soft);
  }
  .ellipsis {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
