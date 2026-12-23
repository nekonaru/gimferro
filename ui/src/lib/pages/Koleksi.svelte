<script lang="ts">
  import { api } from '../api';
  import { t } from '../i18n';
  import { dateTime, gb, playtime } from '../format';
  import { notify } from '../stores';
  import type { Game, GameSort, GameStatus, Storage, Tag } from '../types';
  import Icon from '../components/Icon.svelte';
  import GameEditor from '../components/GameEditor.svelte';

  let {
    storages = [],
    refreshTick = 0,
    refresh,
  }: {
    storages?: Storage[];
    refreshTick?: number;
    refresh: () => void;
  } = $props();

  const statuses: GameStatus[] = ['belum_download', 'sudah_ada', 'dikecualikan', 'dieliminasi'];
  const sorts: GameSort[] = [
    'urutan',
    'nama',
    'ukuran',
    'rating',
    'prioritas',
    'dimainkan',
    'ditambahkan',
    'total_detik',
  ];

  let tab = $state<'list' | 'duplicates' | 'tags'>('list');
  let search = $state('');
  let status = $state<GameStatus | ''>('');
  let storageFilter = $state<number | ''>('');
  let sort = $state<GameSort>('urutan');
  let direction = $state<'asc' | 'desc'>('asc');
  let games = $state<Game[]>([]);
  let groups = $state<Game[][]>([]);
  let keepers = $state<Record<number, number>>({});
  let tags = $state<Tag[]>([]);
  let selectedIds = $state<number[]>([]);
  let editorOpen = $state(false);
  let editing = $state<Game | null>(null);
  let loading = $state(false);

  $effect(() => {
    refreshTick;
    if (tab === 'list') void loadGames();
    else if (tab === 'duplicates') void loadDuplicates();
    else void loadTags();
  });

  async function loadGames() {
    loading = true;
    try {
      games = await api.listGames({
        search: search.trim() || null,
        status: status || null,
        storage_id: storageFilter === '' ? null : Number(storageFilter),
        sort,
        direction,
        limit: 1000,
      });
      const ids = new Set(games.map((game) => game.id));
      selectedIds = selectedIds.filter((id) => ids.has(id));
    } catch (error) {
      notify('error', String(error));
    } finally {
      loading = false;
    }
  }

  async function loadDuplicates() {
    try {
      groups = await api.duplicateGroups();
      const next: Record<number, number> = {};
      for (const group of groups) {
        const key = group[0]?.id ?? 0;
        const previous = keepers[key];
        next[key] = group.some((game) => game.id === previous)
          ? previous
          : (group[0]?.id ?? 0);
      }
      keepers = next;
    } catch (error) {
      notify('error', String(error));
    }
  }

  function groupKey(group: Game[]): number {
    return group[0]?.id ?? 0;
  }

  async function mergeGroup(group: Game[]) {
    const keeper = keepers[groupKey(group)] ?? group[0]?.id;
    if (!keeper) return;
    const others = group.filter((game) => game.id !== keeper).map((game) => game.id);
    if (others.length === 0) return;
    try {
      await api.mergeGames(keeper, others);
      notify('ok', $t('toast.merged', { n: others.length }));
      await loadDuplicates();
      refresh();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function loadTags() {
    try {
      tags = await api.listTags();
    } catch (error) {
      notify('error', String(error));
    }
  }

  function toggleSelection(id: number) {
    selectedIds = selectedIds.includes(id)
      ? selectedIds.filter((value) => value !== id)
      : [...selectedIds, id];
  }

  function toggleAll() {
    selectedIds =
      selectedIds.length === games.length ? [] : games.map((game) => game.id);
  }

  function openEditor(game: Game | null) {
    editing = game;
    editorOpen = true;
  }

  async function afterSave() {
    refresh();
    await loadGames();
  }

  async function bulkMove(target: string) {
    if (target === '' || selectedIds.length === 0) return;
    try {
      const moved = await api.moveGames(
        selectedIds,
        target === 'none' ? null : Number(target),
      );
      notify('ok', $t('toast.moved', { n: moved }));
      selectedIds = [];
      await afterSave();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function bulkStatus(value: string) {
    if (value === '' || selectedIds.length === 0) return;
    try {
      const changed = await api.setStatus(selectedIds, value as GameStatus);
      notify('ok', $t('toast.status', { n: changed }));
      selectedIds = [];
      await afterSave();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function bulkDelete() {
    if (selectedIds.length === 0 || !confirm($t('collection.delete_confirm'))) return;
    try {
      await api.deleteGames(selectedIds);
      notify('ok', $t('toast.deleted'));
      selectedIds = [];
      await afterSave();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function toggleFavorite(game: Game) {
    try {
      await api.setFavorite(game.id, !game.favorit);
      game.favorit = !game.favorit;
      games = [...games];
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function launch(game: Game) {
    try {
      await api.launchGame(game.id);
      notify('ok', $t('toast.launched'));
      refresh();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function eliminate(game: Game) {
    try {
      await api.setStatus([game.id], 'dieliminasi');
      notify('ok', $t('toast.status', { n: 1 }));
      await loadDuplicates();
      refresh();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function deleteGroup(group: Game[]) {
    if (!confirm($t('collection.delete_confirm'))) return;
    try {
      await api.deleteGames(group.map((game) => game.id));
      notify('ok', $t('toast.deleted'));
      await loadDuplicates();
      refresh();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function changeTagColor(tag: Tag, color: string) {
    try {
      await api.setTagColor(tag.id, color);
      tag.color = color;
      tags = [...tags];
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function renameTag(tag: Tag) {
    const name = prompt($t('tags.rename'), tag.nama);
    if (!name || name.trim() === tag.nama) return;
    try {
      await api.renameTag(tag.id, name.trim());
      notify('ok', $t('tags.saved'));
      await loadTags();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function deleteTag(tag: Tag) {
    if (!confirm($t('tags.delete_confirm'))) return;
    try {
      await api.deleteTag(tag.id);
      notify('ok', $t('toast.deleted'));
      await loadTags();
    } catch (error) {
      notify('error', String(error));
    }
  }

  function storageName(id: number | null): string {
    if (id === null) return '-';
    return storages.find((storage) => storage.id === id)?.nama ?? `#${id}`;
  }
</script>

<div class="page">
  <header class="page-head">
    <div>
      <h1>{$t('collection.title')}</h1>
      <p class="muted">{$t('home.subtitle')}</p>
    </div>
    <button class="btn btn-primary" onclick={() => openEditor(null)}>
      <Icon name="plus" size={15} />
      {$t('collection.add')}
    </button>
  </header>

  <div class="tabs">
    <button class={tab === 'list' ? 'active' : ''} onclick={() => (tab = 'list')}>{$t('collection.tab_list')}</button>
    <button class={tab === 'duplicates' ? 'active' : ''} onclick={() => (tab = 'duplicates')}>
      {$t('collection.tab_duplicates')}
      {#if groups.length}<span class="chip chip-warning">{groups.length}</span>{/if}
    </button>
    <button class={tab === 'tags' ? 'active' : ''} onclick={() => (tab = 'tags')}>{$t('collection.tab_tags')}</button>
  </div>

  {#if tab === 'list'}
    <div class="toolbar">
      <div class="search">
        <Icon name="search" size={15} />
        <input class="input" bind:value={search} placeholder={$t('collection.search')} />
      </div>
      <select class="select" bind:value={status} aria-label={$t('collection.status')}>
        <option value="">{$t('common.all')} - {$t('collection.status')}</option>
        {#each statuses as value}
          <option value={value}>{$t(`status.${value}`)}</option>
        {/each}
      </select>
      <select class="select" bind:value={storageFilter} aria-label={$t('collection.storage')}>
        <option value="">{$t('common.all')} - {$t('collection.storage')}</option>
        {#each storages as storage (storage.id)}
          <option value={storage.id}>{storage.nama}</option>
        {/each}
      </select>
      <select class="select" bind:value={sort} aria-label={$t('collection.sort')}>
        {#each sorts as value}
          <option value={value}>{$t(`sort.${value}`)}</option>
        {/each}
      </select>
      <button class="btn btn-icon" onclick={() => (direction = direction === 'asc' ? 'desc' : 'asc')} title={direction}>
        <Icon name="down" size={14} />
      </button>
      <span class="chip">{games.length} {$t('common.games')}</span>
    </div>

    {#if selectedIds.length > 0}
      <div class="bulk">
        <strong>{selectedIds.length} {$t('collection.selected')}</strong>
        <select class="select" onchange={(event) => { bulkMove(event.currentTarget.value); event.currentTarget.value = ''; }}>
          <option value="">{$t('collection.move_to')}...</option>
          <option value="none">{$t('game.no_storage')}</option>
          {#each storages as storage (storage.id)}
            <option value={storage.id}>{storage.nama}</option>
          {/each}
        </select>
        <select class="select" onchange={(event) => { bulkStatus(event.currentTarget.value); event.currentTarget.value = ''; }}>
          <option value="">{$t('collection.set_status')}...</option>
          {#each statuses as value}
            <option value={value}>{$t(`status.${value}`)}</option>
          {/each}
        </select>
        <button class="btn btn-danger btn-sm" onclick={bulkDelete}>
          <Icon name="trash" size={13} />{$t('collection.delete')}
        </button>
        <button class="btn btn-ghost btn-sm" onclick={() => (selectedIds = [])}>{$t('common.cancel')}</button>
      </div>
    {/if}

    <div class="table-wrap">
      <table class="data-table">
        <thead>
          <tr>
            <th class="check">
              <input type="checkbox" checked={games.length > 0 && selectedIds.length === games.length} onchange={toggleAll} />
            </th>
            <th>{$t('game.name')}</th>
            <th>{$t('collection.status')}</th>
            <th>{$t('collection.storage')}</th>
            <th class="num">{$t('collection.size')}</th>
            <th class="num">{$t('collection.played')}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each games as game (game.id)}
            <tr class={selectedIds.includes(game.id) ? 'selected' : ''}>
              <td class="check">
                <input type="checkbox" checked={selectedIds.includes(game.id)} onchange={() => toggleSelection(game.id)} />
              </td>
              <td class="name-cell">
                <button class="name" onclick={() => openEditor(game)}>{game.nama}</button>
                {#if game.versi}<span class="chip">v{game.versi}</span>{/if}
                {#if game.favorit}<span class="fav"><Icon name="star" size={12} /></span>{/if}
              </td>
              <td><span class="chip status-{game.status}">{$t(`status.${game.status}`)}</span></td>
              <td class="muted">{storageName(game.storage_id)}</td>
              <td class="num mono">{gb(game.ukuran_gb)}</td>
              <td class="num muted small">
                {game.dimainkan_pada ? dateTime(game.dimainkan_pada) : $t('common.never')}
                {#if game.total_detik > 0}<span class="mono"> · {playtime(game.total_detik)}</span>{/if}
              </td>
              <td class="row-actions">
                <button class="btn btn-ghost btn-icon" onclick={() => toggleFavorite(game)} title={$t('collection.favorite')}>
                  <Icon name="star" size={14} />
                </button>
                {#if game.path_exe}
                  <button class="btn btn-ghost btn-icon" onclick={() => launch(game)} title={$t('collection.launch')}>
                    <Icon name="play" size={14} />
                  </button>
                {/if}
                <button class="btn btn-ghost btn-icon" onclick={() => openEditor(game)} title={$t('collection.edit_row')}>
                  <Icon name="edit" size={14} />
                </button>
              </td>
            </tr>
          {:else}
            <tr><td colspan="7"><p class="empty">{$t('collection.empty')}</p></td></tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else if tab === 'duplicates'}
    <div class="dup-list">
      {#if groups.length === 0}
        <p class="empty">{$t('duplicates.empty')}</p>
      {:else}
        <p class="muted small">{$t('duplicates.hint')}</p>
        {#each groups as group, index (group[0]?.id)}
          <section class="card dup-group">
            <div class="spread">
              <h3>{$t('duplicates.group')} {index + 1} <span class="muted small">{$t('duplicates.count', { n: group.length })}</span></h3>
              <div class="row">
                <button class="btn btn-sm btn-primary" onclick={() => mergeGroup(group)}>
                  <Icon name="import" size={13} />{$t('duplicates.merge')}
                </button>
                <button class="btn btn-sm btn-danger" onclick={() => deleteGroup(group)}>
                  <Icon name="trash" size={13} />{$t('duplicates.delete_group')}
                </button>
              </div>
            </div>
            {#each group as game (game.id)}
              <div class="dup-row">
                <label class="keeper" title={$t('duplicates.keeper')}>
                  <input
                    type="radio"
                    name="keeper-{groupKey(group)}"
                    checked={(keepers[groupKey(group)] ?? group[0]?.id) === game.id}
                    onchange={() => (keepers[groupKey(group)] = game.id)}
                  />
                </label>
                <span class="grow">
                  <strong>{game.nama}</strong>
                  {#if game.versi}<span class="chip">v{game.versi}</span>{/if}
                  <span class="muted small"> · {gb(game.ukuran_gb)} · {storageName(game.storage_id)}</span>
                </span>
                <button class="btn btn-sm" onclick={() => eliminate(game)}>{$t('duplicates.mark_eliminated')}</button>
                <button class="btn btn-sm btn-ghost" onclick={() => openEditor(game)}>{$t('common.edit')}</button>
              </div>
            {/each}
          </section>
        {/each}
      {/if}
    </div>
  {:else}
    <div class="tag-list">
      {#if tags.length === 0}
        <p class="empty">{$t('tags.empty')}</p>
      {:else}
        {#each tags as tag (tag.id)}
          <div class="tag-row">
            <span class="tag-dot" style="background:{tag.color ?? 'var(--muted)'}"></span>
            <span class="grow">{tag.nama}</span>
            <input class="color" type="color" value={tag.color ?? '#c6f432'} onchange={(event) => changeTagColor(tag, event.currentTarget.value)} aria-label={$t('tags.color')} />
            <button class="btn btn-sm" onclick={() => renameTag(tag)}>{$t('tags.rename')}</button>
            <button class="btn btn-sm btn-danger" onclick={() => deleteTag(tag)}>{$t('common.delete')}</button>
          </div>
        {/each}
      {/if}
    </div>
  {/if}
</div>

{#if editorOpen}
  <GameEditor game={editing} {storages} onclose={() => (editorOpen = false)} onsaved={afterSave} />
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 12px;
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
  .toolbar {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-wrap: wrap;
  }
  .search {
    display: flex;
    align-items: center;
    gap: 7px;
    flex: 1;
    min-width: 220px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    padding: 0 10px;
    color: var(--muted);
  }
  .search .input {
    border: none;
    background: none;
    flex: 1;
    padding: 7px 0;
  }
  .search:focus-within {
    border-color: var(--accent);
  }
  .bulk {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-wrap: wrap;
    padding: 8px 10px;
    border: 1px solid color-mix(in srgb, var(--accent) 30%, var(--line));
    background: var(--accent-soft);
    border-radius: var(--radius-sm);
  }
  .table-wrap {
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--surface);
    overflow: auto;
    max-height: calc(100vh - 250px);
  }
  .check {
    width: 34px;
  }
  .num {
    text-align: right;
  }
  th.num {
    text-align: right;
  }
  .name-cell {
    display: flex;
    align-items: center;
    gap: 7px;
    max-width: 520px;
  }
  .name {
    background: none;
    border: none;
    padding: 0;
    color: var(--text);
    font-weight: 550;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name:hover {
    color: var(--accent);
  }
  .fav {
    color: var(--accent);
    display: inline-flex;
  }
  .status-sudah_ada {
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 35%, transparent);
    background: var(--accent-soft);
  }
  .status-dikecualikan {
    color: var(--warning);
    border-color: color-mix(in srgb, var(--warning) 35%, transparent);
    background: var(--warning-soft);
  }
  .status-dieliminasi {
    color: var(--danger);
    border-color: color-mix(in srgb, var(--danger) 35%, transparent);
    background: var(--danger-soft);
  }
  .row-actions {
    white-space: nowrap;
    text-align: right;
  }
  .dup-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .dup-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .dup-group h3 {
    font-size: 14px;
  }
  .dup-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px;
    border: 1px solid var(--line-soft);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }
  .keeper {
    display: flex;
    align-items: center;
    padding: 0 3px;
  }
  .tag-list {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--surface);
    overflow: hidden;
  }
  .tag-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 12px;
    border-bottom: 1px solid var(--line-soft);
  }
  .tag-row:last-child {
    border-bottom: none;
  }
  .tag-dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
  }
  .color {
    width: 30px;
    height: 26px;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: none;
  }
</style>
