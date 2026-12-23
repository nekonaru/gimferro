<script lang="ts">
  import { api } from '../api';
  import { t } from '../i18n';
  import { gb } from '../format';
  import { notify } from '../stores';
  import type { Storage, StorageSummary, StorageType } from '../types';
  import Icon from '../components/Icon.svelte';
  import Modal from '../components/Modal.svelte';
  import CapacityBar from '../components/CapacityBar.svelte';

  let { refreshTick = 0, refresh }: { refreshTick?: number; refresh: () => void } = $props();

  const types: StorageType[] = ['hdd_eksternal', 'laptop_hdd', 'laptop_ssd', 'virtual'];

  let summaries = $state<StorageSummary[]>([]);
  let formOpen = $state(false);
  let editing = $state<Storage | null>(null);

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
