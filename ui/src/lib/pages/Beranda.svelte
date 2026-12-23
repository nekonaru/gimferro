<script lang="ts">
  import { api } from '../api';
  import { t } from '../i18n';
  import { gb, number, playtime } from '../format';
  import { notify } from '../stores';
  import type { CollectionStats, Game, SessionInfo, StorageSummary } from '../types';
  import Icon from '../components/Icon.svelte';
  import CapacityBar from '../components/CapacityBar.svelte';

  let {
    summaries,
    refreshTick = 0,
    onNavigate,
    onAddGame,
  }: {
    summaries: StorageSummary[];
    refreshTick?: number;
    onNavigate: (page: string) => void;
    onAddGame: () => void;
  } = $props();

  let stats = $state<CollectionStats | null>(null);
  let sessions = $state<SessionInfo[]>([]);
  let pick = $state<Game | null>(null);
  let weeklyGoal = $state(0);
  let loading = $state(true);

  $effect(() => {
    refreshTick;
    void load();
  });

  async function load() {
    loading = true;
    try {
      const [nextStats, nextSessions, settings] = await Promise.all([
        api.collectionStats(),
        api.activeSessions(),
        api.getSettings(),
      ]);
      stats = nextStats;
      sessions = nextSessions;
      weeklyGoal = settings.weekly_goal_minutes;
    } catch (error) {
      notify('error', $t('toast.error', { message: String(error) }));
    } finally {
      loading = false;
    }
  }

  async function randomPick() {
    try {
      const games = await api.listGames({ status: 'sudah_ada', sort: 'nama' });
      const candidates = games.filter((game) => !game.selesai_main);
      if (candidates.length === 0) {
        notify('info', $t('home.random_hint'));
        return;
      }
      pick = candidates[Math.floor(Math.random() * candidates.length)];
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function stopSession(session: SessionInfo) {
    try {
      await api.stopSession(session.session_id);
      notify('ok', $t('toast.stopped'));
      await load();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function quickBackup() {
    try {
      await api.createBackup();
      notify('ok', $t('toast.backup'));
    } catch (error) {
      notify('error', String(error));
    }
  }

  const totalCapacity = $derived(
    summaries.reduce((sum, item) => sum + (item.storage.kapasitas_gb ?? 0), 0),
  );
  const totalUsed = $derived(summaries.reduce((sum, item) => sum + item.total_gb, 0));
  const goalMinutes = $derived(Math.round((stats?.week_play_seconds ?? 0) / 60));
  const goalPercent = $derived(
    weeklyGoal > 0 ? Math.min(100, Math.round((goalMinutes / weeklyGoal) * 100)) : 0,
  );
</script>

<div class="page">
  <header class="page-head">
    <div>
      <h1>{$t('home.title')}</h1>
      <p class="muted">{$t('home.subtitle')}</p>
    </div>
    <button class="btn" onclick={() => onNavigate('data')}>
      <Icon name="keyboard" size={15} />
      Ctrl+K
    </button>
  </header>

  <section class="stats">
    <div class="card stat">
      <span class="stat-label">{$t('home.total_games')}</span>
      <strong class="mono">{number(stats?.total_games ?? 0)}</strong>
      <span class="muted small">{$t('home.completed')}: {stats?.completed ?? 0}</span>
    </div>
    <div class="card stat">
      <span class="stat-label">{$t('home.total_size')}</span>
      <strong class="mono">{gb(stats?.total_size_gb ?? 0)}</strong>
      <span class="muted small">{$t('stats.average')}: {gb(stats?.average_size_gb ?? 0)}</span>
    </div>
    <div class="card stat">
      <span class="stat-label">{$t('home.week_play')}</span>
      <strong class="mono">{playtime(stats?.week_play_seconds ?? 0)}</strong>
      <span class="muted small">{$t('stats.playtime')}: {playtime(stats?.total_play_seconds ?? 0)}</span>
    </div>
    <div class="card stat">
      <span class="stat-label">{$t('storage.total_capacity')}</span>
      <strong class="mono">{gb(totalCapacity, 0)}</strong>
      <span class="muted small">{$t('storage.total_used')}: {gb(totalUsed)}</span>
    </div>
  </section>

  <div class="grid">
    <section class="card capacity-card">
      <div class="spread">
        <div>
          <h2>{$t('home.capacity')}</h2>
          <p class="muted small">{$t('home.capacity_hint')}</p>
        </div>
        <button class="btn btn-sm" onclick={() => onNavigate('storage')}>
          {$t('nav.storage')}
        </button>
      </div>
      <div class="capacity-list">
        {#each summaries as summary (summary.storage.id)}
          <CapacityBar {summary} compact onopen={() => onNavigate('storage')} />
        {:else}
          <p class="empty">{$t('home.no_storage')}</p>
        {/each}
      </div>
    </section>

    <div class="side">
      <section class="card">
        <div class="spread">
          <h2>{$t('home.random')}</h2>
          <button class="btn btn-sm btn-primary" onclick={randomPick}>
            <Icon name="gamepad" size={14} />
            {$t('home.random')}
          </button>
        </div>
        {#if pick}
          <div class="pick">
            <strong>{pick.nama}</strong>
            <span class="muted small">{pick.versi ? `v${pick.versi}` : ''} {gb(pick.ukuran_gb)}</span>
          </div>
        {:else}
          <p class="muted small">{$t('home.random_hint')}</p>
        {/if}
      </section>

      <section class="card">
        <div class="spread">
          <h2>{$t('home.weekly_goal')}</h2>
          <span class="mono small">{goalMinutes} / {weeklyGoal} {$t('common.minutes')}</span>
        </div>
        <div class="progress">
          <span style="width:{goalPercent}%"></span>
        </div>
        {#if weeklyGoal > 0 && goalPercent >= 100}
          <span class="chip chip-accent">{$t('home.goal_reached')}</span>
        {:else if weeklyGoal === 0}
          <p class="muted small">{$t('settings.weekly_goal')}</p>
        {/if}
      </section>

      <section class="card">
        <div class="spread">
          <h2>{$t('home.sessions')}</h2>
          <span class="chip">{sessions.length}</span>
        </div>
        {#if sessions.length === 0}
          <p class="muted small">{$t('game.no_sessions')}</p>
        {:else}
          {#each sessions as session (session.session_id)}
            <div class="session">
              <div class="grow">
                <strong>{session.game_name}</strong>
                <div class="muted small">{new Date(session.started_at).toLocaleTimeString()}</div>
              </div>
              <button class="btn btn-sm btn-danger" onclick={() => stopSession(session)}>
                <Icon name="stop" size={13} />
                {$t('home.stop')}
              </button>
            </div>
          {/each}
        {/if}
      </section>

      <section class="card">
        <h2>{$t('home.quick')}</h2>
        <div class="quick">
          <button class="btn" onclick={onAddGame}><Icon name="plus" size={15} />{$t('home.add_game')}</button>
          <button class="btn" onclick={() => onNavigate('data')}><Icon name="import" size={15} />{$t('home.import')}</button>
          <button class="btn" onclick={quickBackup}><Icon name="backup" size={15} />{$t('home.backup')}</button>
        </div>
      </section>
    </div>
  </div>

  <section class="card">
    <div class="spread">
      <h2>{$t('home.top_games')}</h2>
      <button class="btn btn-sm btn-ghost" onclick={() => onNavigate('koleksi')}>
        {$t('home.open_collection')}
        <Icon name="chevron" size={13} />
      </button>
    </div>
    {#if !stats || stats.top_games.length === 0}
      <p class="empty">{$t('home.no_games')}</p>
    {:else}
      <ol class="top-list">
        {#each stats.top_games as game, index (game.id)}
          <li>
            <span class="rank mono">{index + 1}</span>
            <span class="grow ellipsis">{game.nama}</span>
            <span class="mono muted">{gb(game.ukuran_gb)}</span>
          </li>
        {/each}
      </ol>
    {/if}
  </section>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .page-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }
  h1 {
    font-size: 22px;
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
    gap: 10px;
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .stat strong {
    font-size: 21px;
    font-weight: 650;
  }
  .stat-label {
    font-size: 12px;
    color: var(--muted);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(280px, 1fr);
    gap: 12px;
    align-items: start;
  }
  @media (max-width: 1000px) {
    .grid {
      grid-template-columns: 1fr;
    }
  }
  .capacity-card {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .capacity-list {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .side {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .pick {
    margin-top: 10px;
    padding: 10px;
    border: 1px dashed var(--line);
    border-radius: var(--radius-sm);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .session {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 0;
    border-bottom: 1px solid var(--line-soft);
  }
  .session:last-child {
    border-bottom: none;
  }
  .quick {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
  .top-list {
    list-style: none;
    margin: 10px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .top-list li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 4px;
    border-bottom: 1px solid var(--line-soft);
  }
  .top-list li:last-child {
    border-bottom: none;
  }
  .rank {
    width: 22px;
    color: var(--muted);
    font-size: 12px;
  }
  .ellipsis {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
