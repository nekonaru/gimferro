<script lang="ts">
  import { api } from '../api';
  import { t } from '../i18n';
  import { gb } from '../format';
  import { notify } from '../stores';
  import type { HddSuggestion, Storage, StorageSummary, StorageType } from '../types';
  import Icon from '../components/Icon.svelte';
  import Modal from '../components/Modal.svelte';
  import CapacityBar from '../components/CapacityBar.svelte';

  let { refreshTick = 0, refresh }: { refreshTick?: number; refresh: () => void } = $props();

  const types: StorageType[] = ['hdd_eksternal', 'laptop_hdd', 'laptop_ssd', 'virtual'];

  let summaries = $state<StorageSummary[]>([]);
  let formOpen = $state(false);
  let editing = $state<Storage | null>(null);
  let view = $state<'drives' | 'suggestion'>('drives');
  let suggestion = $state<HddSuggestion | null>(null);
  let loadingSuggestion = $state(false);

  let nama = $state('');
  let tipe = $state<StorageType>('hdd_eksternal');
  let kapasitas = $state(1000);
  let batas = $state(900);
  let grup = $state('');
  let folder = $state('');

  $effect(() => {
    refreshTick;
    void load();
  });

  $effect(() => {
    if (view === 'suggestion') void loadSuggestion();
  });

  async function loadSuggestion() {
    loadingSuggestion = true;
    try {
      suggestion = await api.suggestHdd();
    } catch (error) {
      notify('error', String(error));
    } finally {
      loadingSuggestion = false;
    }
  }

  async function load() {
    try {
      summaries = await api.storageSummaries();
    } catch (error) {
      notify('error', String(error));
    }
  }

  function openForm(storage: Storage | null) {
    editing = storage;
    nama = storage?.nama ?? '';
    tipe = storage?.tipe ?? 'hdd_eksternal';
    kapasitas = storage?.kapasitas_gb ?? 1000;
    batas = storage?.batas_gb ?? 900;
    grup = storage?.grup ?? '';
    folder = storage?.folder_path ?? '';
    formOpen = true;
  }

  async function save() {
    if (!nama.trim()) return;
    try {
      const payload: Storage = {
        id: editing?.id ?? 0,
        nama: nama.trim(),
        tipe,
        kapasitas_gb: Number(kapasitas) || null,
        batas_gb: Number(batas) || null,
        urutan: editing?.urutan ?? summaries.length,
        grup: grup.trim() || null,
        folder_path: folder.trim() || null,
      };
      await api.saveStorage(payload);
      notify('ok', $t('toast.saved'));
      formOpen = false;
      refresh();
      await load();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function remove(storage: Storage) {
    if (!confirm($t('storage.delete_confirm'))) return;
    try {
      await api.deleteStorage(storage.id);
      notify('ok', $t('toast.deleted'));
      refresh();
      await load();
    } catch (error) {
      notify('error', String(error));
    }
  }

  const totalCapacity = $derived(
    summaries.reduce((sum, item) => sum + (item.storage.kapasitas_gb ?? 0), 0),
  );
  const totalUsed = $derived(summaries.reduce((sum, item) => sum + item.total_gb, 0));
</script>

<div class="page">
  <header class="page-head">
    <div>
      <h1>{$t('storage.title')}</h1>
      <p class="muted">{$t('storage.subtitle')}</p>
    </div>
    <button class="btn btn-primary" onclick={() => openForm(null)}>
      <Icon name="plus" size={15} />
      {$t('storage.add')}
    </button>
  </header>

  <div class="tabs">
    <button class={view === 'drives' ? 'active' : ''} onclick={() => (view = 'drives')}>{$t('storage.tab_drives')}</button>
    <button class={view === 'suggestion' ? 'active' : ''} onclick={() => (view = 'suggestion')}>{$t('storage.tab_suggestion')}</button>
  </div>

  {#if view === 'drives'}
    <div class="totals card">
      <div>
        <span class="muted small">{$t('storage.total_capacity')}</span>
        <strong class="mono">{gb(totalCapacity, 0)}</strong>
      </div>
      <div>
        <span class="muted small">{$t('storage.total_used')}</span>
        <strong class="mono">{gb(totalUsed)}</strong>
      </div>
      <div>
        <span class="muted small">{$t('home.remaining')}</span>
        <strong class="mono">{gb(totalCapacity - totalUsed)}</strong>
      </div>
      <div>
        <span class="muted small">{$t('storage.title')}</span>
        <strong class="mono">{summaries.length}</strong>
      </div>
    </div>

    {#if summaries.length === 0}
      <p class="empty">{$t('storage.empty')}</p>
    {:else}
      <div class="grid">
        {#each summaries as summary (summary.storage.id)}
          <div class="card storage-card">
            <CapacityBar {summary} />
            <div class="meta">
              <span class="muted small grow">
                {$t('storage.games_count', { n: summary.game_count })}
                {#if summary.storage.folder_path}
                  · <span class="mono">{summary.storage.folder_path}</span>
                {/if}
              </span>
              <button class="btn btn-sm" onclick={() => openForm(summary.storage)}>
                <Icon name="edit" size={13} />{$t('common.edit')}
              </button>
              <button class="btn btn-sm btn-danger" onclick={() => remove(summary.storage)}>
                <Icon name="trash" size={13} />
              </button>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  {:else}
    <section class="card stack">
      <div class="spread">
        <div>
          <h2>{$t('storage.tab_suggestion')}</h2>
          <p class="muted small">{$t('storage.suggestion_hint')}</p>
        </div>
        <button class="btn btn-sm" onclick={loadSuggestion} disabled={loadingSuggestion}>
          <Icon name="refresh" size={13} />{$t('storage.recalculate')}
        </button>
      </div>

      {#if !suggestion || suggestion.bins.length === 0}
        <p class="empty">{$t('storage.suggestion_empty')}</p>
      {:else}
        {#each suggestion.bins as bin (bin.storage_id)}
          <div class="bin">
            <div class="spread">
              <strong>{bin.storage_name}</strong>
              <span class="mono small">{gb(bin.total_gb)} / {gb(bin.limit_gb, 0)}</span>
            </div>
            <div class="progress">
              <span style="width:{Math.min(100, bin.limit_gb > 0 ? (bin.total_gb / bin.limit_gb) * 100 : 0)}%"></span>
            </div>
            <div class="row wrap">
              <span class="chip">{$t('storage.suggestion_base')}: {gb(bin.base_gb)}</span>
              <span class="chip chip-accent">{$t('storage.suggestion_planned')}: {gb(bin.planned_gb)}</span>
            </div>
            {#if bin.games.length}
              <ul class="plan-list">
                {#each bin.games as game (game.game_id)}
                  <li><span class="grow">{game.game_name}</span><span class="mono muted">{gb(game.size_gb)}</span></li>
                {/each}
              </ul>
            {:else}
              <p class="muted small">{$t('storage.suggestion_empty')}</p>
            {/if}
          </div>
        {/each}

        {#if suggestion.unplaced.length}
          <div class="unplaced">
            <strong class="small">{$t('storage.suggestion_unplaced')} ({suggestion.unplaced.length})</strong>
            <ul class="plan-list">
              {#each suggestion.unplaced as game (game.game_id)}
                <li><span class="grow">{game.game_name}</span><span class="mono muted">{gb(game.size_gb)}</span></li>
              {/each}
            </ul>
          </div>
        {/if}
      {/if}
    </section>
  {/if}
</div>

{#if formOpen}
  <Modal title={editing ? $t('storage.edit') : $t('storage.add')} width="560px" onclose={() => (formOpen = false)}>
    <div class="form">
      <div class="field">
        <label for="storage-name">{$t('storage.name')}</label>
        <input id="storage-name" class="input" bind:value={nama} placeholder="HDD Eksternal 1" />
      </div>
      <div class="cols">
        <div class="field">
          <label for="storage-type">{$t('storage.type')}</label>
          <select id="storage-type" class="select" bind:value={tipe}>
            {#each types as value}
              <option value={value}>{$t(`type.${value}`)}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label for="storage-group">{$t('storage.group')}</label>
          <input id="storage-group" class="input" bind:value={grup} />
        </div>
        <div class="field">
          <label for="storage-capacity">{$t('storage.capacity')}</label>
          <input id="storage-capacity" class="input" type="number" min="0" bind:value={kapasitas} />
        </div>
        <div class="field">
          <label for="storage-limit">{$t('storage.limit')}</label>
          <input id="storage-limit" class="input" type="number" min="0" bind:value={batas} />
          <span class="muted small">{$t('storage.limit_hint')}</span>
        </div>
      </div>
      <div class="field">
        <label for="storage-folder">{$t('storage.folder')}</label>
        <input id="storage-folder" class="input mono" bind:value={folder} placeholder="D:\Games" />
      </div>
      <footer>
        <button class="btn" onclick={() => (formOpen = false)}>{$t('common.cancel')}</button>
        <button class="btn btn-primary" onclick={save}>{$t('common.save')}</button>
      </footer>
    </div>
  </Modal>
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 14px;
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
  .totals {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
    gap: 12px;
  }
  .totals > div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .totals strong {
    font-size: 18px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
    gap: 10px;
  }
  .storage-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .bin {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }
  .plan-list {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 220px;
    overflow: auto;
  }
  .plan-list li {
    display: flex;
    gap: 10px;
    padding: 4px 2px;
    border-bottom: 1px solid var(--line-soft);
    font-size: 13px;
  }
  .plan-list li:last-child {
    border-bottom: none;
  }
  .unplaced {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px;
    border: 1px solid color-mix(in srgb, var(--warning) 35%, transparent);
    background: var(--warning-soft);
    border-radius: var(--radius-sm);
  }
  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
</style>
