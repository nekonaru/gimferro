<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { api } from '../api';
  import { t } from '../i18n';
  import { dateTime, gb, playtime } from '../format';
  import { notify } from '../stores';
  import type { Game, GameDetail, GameStatus, Storage } from '../types';
  import Modal from './Modal.svelte';
  import Icon from './Icon.svelte';

  let {
    game = null,
    storages,
    onclose,
    onsaved,
  }: {
    game: Game | null;
    storages: Storage[];
    onclose: () => void;
    onsaved: () => void;
  } = $props();

  const statuses: GameStatus[] = ['belum_download', 'sudah_ada', 'dikecualikan', 'dieliminasi'];

  // Snapshot the prop once: the editor is mounted fresh for every game, and
  // every field below is user-editable afterwards.
  // svelte-ignore state_referenced_locally
  const initial = game;

  let nama = $state(initial?.nama ?? '');
  let versi = $state(initial?.versi ?? '');
  let ukuran = $state(initial?.ukuran_gb ?? 0);
  let status = $state<GameStatus>(initial?.status ?? 'belum_download');
  let storageId = $state<number | null>(initial?.storage_id ?? null);
  let catatan = $state(initial?.catatan ?? '');
  let alasan = $state(initial?.alasan ?? '');
  let asalStorage = $state(initial?.asal_storage ?? '');
  let rating = $state(initial?.rating ?? 0);
  let prioritas = $state(initial?.prioritas ?? 0);
  let targetMinutes = $state(initial?.target_minutes ?? 0);
  let favorit = $state(initial?.favorit ?? false);
  let selesai = $state(initial?.selesai_main ?? false);
  let pathExe = $state(initial?.path_exe ?? '');
  let tagText = $state('');
  let detail = $state<GameDetail | null>(null);
  let saving = $state(false);

  $effect(() => {
    if (game?.id) void loadDetail(game.id);
  });

  async function loadDetail(id: number) {
    try {
      detail = await api.gameDetail(id);
      tagText = detail.tags.map((tag) => tag.nama).join(', ');
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function pickExe() {
    const picked = await open({
      multiple: false,
      filters: [{ name: 'Executable', extensions: ['exe'] }],
    });
    if (typeof picked === 'string') pathExe = picked;
  }

  async function save() {
    if (!nama.trim()) {
      notify('error', $t('game.name_required'));
      return;
    }
    saving = true;
    try {
      const payload: Game = {
        id: game?.id ?? 0,
        nama: nama.trim(),
        versi: versi.trim() || null,
        ukuran_gb: Number(ukuran) || 0,
        status,
        selesai_main: selesai,
        storage_id: storageId,
        asal_storage: asalStorage.trim() || null,
        alasan: alasan.trim() || null,
        catatan: catatan.trim() || null,
        urutan: game?.urutan ?? 0,
        dibuat_pada: game?.dibuat_pada ?? new Date().toISOString(),
        path_exe: pathExe.trim() || null,
        dimainkan_pada: game?.dimainkan_pada ?? null,
        jumlah_main: game?.jumlah_main ?? 0,
        favorit,
        rating: Number(rating) || 0,
        prioritas: Number(prioritas) || 0,
        folder_path: game?.folder_path ?? null,
        total_detik: game?.total_detik ?? 0,
        target_minutes: Number(targetMinutes) || 0,
      };
      const saved = game?.id ? await api.updateGame(payload) : await api.createGame(payload);
      const tags = tagText
        .split(',')
        .map((tag) => tag.trim())
        .filter(Boolean);
      await api.setGameTags(saved.id, tags);
      notify('ok', $t('toast.saved'));
      onsaved();
      onclose();
    } catch (error) {
      notify('error', $t('toast.error', { message: String(error) }));
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (!game?.id || !confirm($t('game.delete_confirm'))) return;
    try {
      await api.deleteGames([game.id]);
      notify('ok', $t('toast.deleted'));
      onsaved();
      onclose();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function launch() {
    if (!game?.id) return;
    try {
      await api.launchGame(game.id);
      notify('ok', $t('toast.launched'));
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function splitVersion() {
    if (!game?.id) return;
    try {
      const updated = await api.splitVersion(game.id);
      nama = updated.nama;
      versi = updated.versi ?? '';
      notify('ok', $t('toast.saved'));
      await loadDetail(game.id);
      onsaved();
    } catch (error) {
      notify('error', String(error));
    }
  }

  function storageName(id: number | null): string {
    if (id === null) return $t('game.no_storage');
    return storages.find((storage) => storage.id === id)?.nama ?? `#${id}`;
  }
</script>

<Modal
  title={game?.id ? $t('game.edit') : $t('game.new')}
  width="760px"
  onclose={() => onclose()}
>
  <div class="form">
    <section>
      <h3>{$t('game.section_basic')}</h3>
      <div class="cols">
        <div class="field span2">
          <label for="game-name">{$t('game.name')}</label>
          <input id="game-name" class="input" bind:value={nama} placeholder="Hades II" />
        </div>
        <div class="field">
          <label for="game-version">{$t('game.version')}</label>
          <div class="row">
            <input id="game-version" class="input grow" bind:value={versi} placeholder="1.0" />
            {#if game?.id && versi === ''}
              <button class="btn btn-sm" onclick={splitVersion} title={$t('game.split')}>
                {$t('game.split')}
              </button>
            {/if}
          </div>
        </div>
        <div class="field">
          <label for="game-size">{$t('game.size')}</label>
          <input id="game-size" class="input" type="number" min="0" step="0.1" bind:value={ukuran} />
        </div>
        <div class="field">
          <label for="game-status">{$t('game.status')}</label>
          <select id="game-status" class="select" bind:value={status}>
            {#each statuses as value}
              <option value={value}>{$t(`status.${value}`)}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label for="game-storage">{$t('game.storage')}</label>
          <select id="game-storage" class="select" bind:value={storageId}>
            <option value={null}>{$t('game.no_storage')}</option>
            {#each storages as storage (storage.id)}
              <option value={storage.id}>{storage.nama}</option>
            {/each}
          </select>
        </div>
        <div class="field">
          <label for="game-reason">{$t('game.reason')}</label>
          <input id="game-reason" class="input" bind:value={alasan} />
        </div>
        <div class="field">
          <label for="game-origin">{$t('game.origin')}</label>
          <input id="game-origin" class="input" bind:value={asalStorage} />
        </div>
      </div>
    </section>

    <section>
      <h3>{$t('game.section_play')}</h3>
      <div class="cols">
        <div class="field">
          <label for="game-rating">{$t('game.rating')}</label>
          <input id="game-rating" class="input" type="number" min="0" max="5" bind:value={rating} />
        </div>
        <div class="field">
          <label for="game-priority">{$t('game.priority')}</label>
          <input id="game-priority" class="input" type="number" bind:value={prioritas} />
        </div>
        <div class="field">
          <label for="game-target">{$t('game.target')}</label>
          <input id="game-target" class="input" type="number" min="0" bind:value={targetMinutes} />
        </div>
        <div class="checks">
          <label class="check"><input type="checkbox" bind:checked={favorit} /> {$t('game.favorite')}</label>
          <label class="check"><input type="checkbox" bind:checked={selesai} /> {$t('game.completed')}</label>
        </div>
      </div>
    </section>

    <section>
      <h3>{$t('game.section_local')}</h3>
      <div class="field">
        <label for="game-path">{$t('game.path')}</label>
        <div class="row">
          <input id="game-path" class="input grow mono" bind:value={pathExe} placeholder="C:\Games\...\game.exe" />
          <button class="btn" onclick={pickExe}><Icon name="folder" size={14} />{$t('game.pick')}</button>
        </div>
      </div>
      <div class="field">
        <label for="game-tags">{$t('game.tags')} <span class="muted">({$t('game.tags_hint')})</span></label>
        <input id="game-tags" class="input" bind:value={tagText} placeholder="RPG, Indie" />
      </div>
      <div class="field">
        <label for="game-notes">{$t('game.notes')}</label>
        <textarea id="game-notes" class="textarea" bind:value={catatan}></textarea>
      </div>
    </section>

    {#if detail}
      <section>
        <h3>{$t('game.sessions')}</h3>
        <div class="meta-grid">
          <div><span class="muted small">{$t('game.total_play')}</span><strong class="mono">{playtime(detail.game.total_detik)}</strong></div>
          <div><span class="muted small">{$t('game.last_played')}</span><strong>{dateTime(detail.game.dimainkan_pada)}</strong></div>
          <div><span class="muted small">{$t('game.created')}</span><strong>{dateTime(detail.game.dibuat_pada)}</strong></div>
          <div><span class="muted small">{$t('game.storage')}</span><strong>{storageName(detail.game.storage_id)}</strong></div>
        </div>
        {#if detail.sessions.length === 0}
          <p class="muted small">{$t('game.no_sessions')}</p>
        {:else}
          <ul class="plain-list">
            {#each detail.sessions as session}
              <li><span>{dateTime(session.started_at)}</span><span class="mono muted">{playtime(session.duration_seconds)}</span></li>
            {/each}
          </ul>
        {/if}
        <h3 class="sub">{$t('game.history')}</h3>
        {#if detail.history.length === 0}
          <p class="muted small">{$t('game.no_history')}</p>
        {:else}
          <ul class="plain-list">
            {#each detail.history as entry}
              <li>
                <span>{dateTime(entry.waktu)}</span>
                <span class="muted small">{storageName(entry.dari_storage_id)} → {storageName(entry.ke_storage_id)}</span>
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    {/if}

    <footer>
      <div class="row">
        {#if game?.id}
          <button class="btn btn-danger" onclick={remove}><Icon name="trash" size={14} />{$t('common.delete')}</button>
          {#if pathExe}
            <button class="btn" onclick={launch}><Icon name="play" size={14} />{$t('game.launch')}</button>
          {/if}
        {/if}
      </div>
      <div class="row">
        <button class="btn" onclick={onclose}>{$t('common.cancel')}</button>
        <button class="btn btn-primary" onclick={save} disabled={saving}>
          <Icon name="check" size={14} />
          {$t('common.save')}
        </button>
      </div>
    </footer>
  </div>
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h3 {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--muted);
  }
  h3.sub {
    margin-top: 8px;
  }
  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }
  .span2 {
    grid-column: span 2;
  }
  .checks {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 6px;
    padding-top: 14px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 7px;
    font-weight: 500;
  }
  .meta-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
    gap: 8px;
  }
  .meta-grid > div {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }
  .plain-list {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 160px;
    overflow: auto;
  }
  .plain-list li {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 5px 2px;
    border-bottom: 1px solid var(--line-soft);
    font-size: 13px;
  }
  .plain-list li:last-child {
    border-bottom: none;
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }
  @media (max-width: 640px) {
    .cols {
      grid-template-columns: 1fr;
    }
    .span2 {
      grid-column: auto;
    }
  }
</style>
