<script lang="ts">
  import { open, save } from '@tauri-apps/plugin-dialog';
  import { api } from '../api';
  import { t } from '../i18n';
  import { dateTime, fileSize, gb, number, playtime } from '../format';
  import { notify } from '../stores';
  import type {
    ActivityEntry,
    BackupInfo,
    CollectionStats,
    CsvImportPreview,
    HealthFinding,
    ImportMode,
    ImportPreview,
  } from '../types';
  import Icon from '../components/Icon.svelte';

  let { refreshTick = 0, refresh }: { refreshTick?: number; refresh: () => void } = $props();

  type Tab = 'import' | 'export' | 'backup' | 'activity' | 'health';
  let tab = $state<Tab>('import');

  let excelPath = $state('');
  let preview = $state<ImportPreview | null>(null);
  let mode = $state<ImportMode>('gabung');
  let committing = $state(false);

  let csvPath = $state('');
  let csvPreview = $state<CsvImportPreview | null>(null);

  let backups = $state<BackupInfo[]>([]);
  let activity = $state<ActivityEntry[]>([]);
  let findings = $state<HealthFinding[]>([]);
  let stats = $state<CollectionStats | null>(null);

  $effect(() => {
    refreshTick;
    if (tab === 'backup') void loadBackups();
    else if (tab === 'activity') void loadActivity();
    else if (tab === 'health') void loadHealth();
  });

  async function chooseExcel() {
    const picked = await open({
      multiple: false,
      filters: [{ name: 'Excel', extensions: ['xlsx', 'xlsm', 'xls'] }],
    });
    if (typeof picked === 'string') {
      excelPath = picked;
      preview = null;
      await runPreview();
    }
  }

  async function runPreview() {
    if (!excelPath) return;
    try {
      preview = await api.previewExcel(excelPath);
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function commitExcel() {
    if (!preview) return;
    committing = true;
    try {
      const result = await api.commitExcel(preview, mode);
      notify(
        'ok',
        $t('import.done', { games: result.games_added, storages: result.storages_added }),
      );
      preview = null;
      refresh();
    } catch (error) {
      notify('error', $t('toast.error', { message: String(error) }));
    } finally {
      committing = false;
    }
  }

  async function chooseCsv() {
    const picked = await open({
      multiple: false,
      filters: [{ name: 'CSV', extensions: ['csv'] }],
    });
    if (typeof picked === 'string') {
      csvPath = picked;
      try {
        csvPreview = await api.previewCsv(csvPath);
      } catch (error) {
        notify('error', String(error));
      }
    }
  }

  async function commitCsv() {
    if (!csvPreview) return;
    try {
      const result = await api.commitCsv(csvPreview);
      notify('ok', $t('import.csv_done', { games: result.games_added }));
      csvPreview = null;
      refresh();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function exportExcel() {
    const path = await save({
      defaultPath: 'Koleksi Game.xlsx',
      filters: [{ name: 'Excel', extensions: ['xlsx'] }],
    });
    if (!path) return;
    try {
      await api.exportExcel(path);
      notify('ok', $t('export.done'));
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function exportCsv() {
    const path = await save({
      defaultPath: 'koleksi-game.csv',
      filters: [{ name: 'CSV', extensions: ['csv'] }],
    });
    if (!path) return;
    try {
      await api.exportCsv(path);
      notify('ok', $t('export.done'));
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function loadBackups() {
    try {
      backups = await api.listBackups();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function createBackup() {
    try {
      await api.createBackup();
      notify('ok', $t('backup.created'));
      await loadBackups();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function restoreBackup(backup: BackupInfo) {
    if (!confirm($t('backup.restore_confirm'))) return;
    try {
      await api.restoreBackup(backup.path);
      notify('ok', $t('backup.restored'));
      refresh();
      await loadBackups();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function loadActivity() {
    try {
      activity = await api.listActivity(100);
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function undo(entry: ActivityEntry) {
    if (!confirm($t('activity.undo_confirm'))) return;
    try {
      await api.undoActivity(entry.id);
      notify('ok', $t('toast.undo'));
      refresh();
      await loadActivity();
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function loadHealth() {
    try {
      [findings, stats] = await Promise.all([api.healthReport(), api.collectionStats()]);
    } catch (error) {
      notify('error', String(error));
    }
  }

  async function ignore(finding: HealthFinding) {
    try {
      await api.ignoreHealth(finding.key, null);
      await loadHealth();
    } catch (error) {
      notify('error', String(error));
    }
  }
</script>

<div class="page">
  <header class="page-head">
    <div>
      <h1>{$t('data.title')}</h1>
      <p class="muted">{$t('export.hint')}</p>
    </div>
  </header>

  <div class="tabs">
    <button class={tab === 'import' ? 'active' : ''} onclick={() => (tab = 'import')}>{$t('data.tab_import')}</button>
    <button class={tab === 'export' ? 'active' : ''} onclick={() => (tab = 'export')}>{$t('data.tab_export')}</button>
    <button class={tab === 'backup' ? 'active' : ''} onclick={() => (tab = 'backup')}>{$t('data.tab_backup')}</button>
    <button class={tab === 'activity' ? 'active' : ''} onclick={() => (tab = 'activity')}>{$t('data.tab_activity')}</button>
    <button class={tab === 'health' ? 'active' : ''} onclick={() => (tab = 'health')}>{$t('data.tab_health')}</button>
  </div>

  {#if tab === 'import'}
    <div class="split">
      <section class="card stack">
        <h2>{$t('import.file')}</h2>
        <div class="row">
          <input class="input grow mono" value={excelPath} readonly placeholder="Koleksi Game.xlsx" />
          <button class="btn" onclick={chooseExcel}><Icon name="folder" size={14} />{$t('common.choose_file')}</button>
        </div>
        <div class="modes">
          <label class={mode === 'gabung' ? 'mode active' : 'mode'}>
            <input type="radio" bind:group={mode} value="gabung" />
            <div>
              <strong>{$t('import.merge')}</strong>
              <p class="muted small">{$t('import.merge_hint')}</p>
            </div>
          </label>
          <label class={mode === 'ganti_semua' ? 'mode active' : 'mode'}>
            <input type="radio" bind:group={mode} value="ganti_semua" />
            <div>
              <strong>{$t('import.replace')}</strong>
              <p class="muted small">{$t('import.replace_hint')}</p>
            </div>
          </label>
        </div>
        <div class="row">
          <button class="btn" onclick={runPreview} disabled={!excelPath}>
            <Icon name="search" size={14} />{$t('import.preview')}
          </button>
          <button class="btn btn-primary" onclick={commitExcel} disabled={!preview || committing}>
            <Icon name="import" size={14} />{$t('import.commit')}
          </button>
        </div>
        {#if !excelPath}
          <p class="muted small">{$t('import.empty')}</p>
        {/if}
      </section>

      {#if preview}
        <section class="card stack">
          <div class="row wrap">
            <span class="chip chip-accent">{$t('import.storages')}: {preview.storages.length}</span>
            <span class="chip chip-accent">{$t('import.games')}: {preview.games.length}</span>
            {#if preview.skipped_sheets.length}
              <span class="chip">{$t('import.skipped')}: {preview.skipped_sheets.join(', ')}</span>
            {/if}
            {#if preview.warnings.length}
              <span class="chip chip-warning">{$t('import.warnings')}: {preview.warnings.length}</span>
            {/if}
          </div>

          {#if preview.warnings.length}
            <ul class="warnings">
              {#each preview.warnings as warning}
                <li>{warning}</li>
              {/each}
            </ul>
          {/if}

          <div class="mini-table">
            <table class="data-table">
              <thead><tr><th>{$t('storage.title')}</th><th class="num">{$t('import.games')}</th><th class="num">GB</th></tr></thead>
              <tbody>
                {#each preview.storages as storage (storage.sheet_name)}
                  <tr>
                    <td>{storage.sheet_name}</td>
                    <td class="num mono">{storage.game_count}</td>
                    <td class="num mono">{gb(storage.total_gb)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>

          {#if preview.ringkasan && preview.ringkasan.rows.length}
            <h3>{$t('import.ringkasan')}</h3>
            <div class="mini-table">
              <table class="data-table">
                <thead>
                  <tr>
                    <th>Ringkasan</th>
                    <th class="num">{$t('import.expected')}</th>
                    <th class="num">{$t('import.actual')}</th>
                    <th></th>
                  </tr>
                </thead>
                <tbody>
                  {#each preview.ringkasan.rows as row (row.label)}
                    <tr>
                      <td>{row.label}</td>
                      <td class="num mono">{row.expected_count ?? '-'} / {row.expected_gb === null ? '-' : gb(row.expected_gb)}</td>
                      <td class="num mono">{row.actual_count} / {gb(row.actual_gb)}</td>
                      <td class="num">
                        {#if row.expected_count === null}
                          <span class="chip">-</span>
                        {:else if row.expected_count === row.actual_count && (row.expected_gb === null || Math.abs(row.expected_gb - row.actual_gb) < 0.05)}
                          <span class="chip chip-accent">{$t('import.match')}</span>
                        {:else}
                          <span class="chip chip-warning">{$t('import.diff')}</span>
                        {/if}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}
        </section>
      {/if}

      <section class="card stack">
        <h2>CSV</h2>
        <div class="row">
          <input class="input grow mono" value={csvPath} readonly placeholder="koleksi-game.csv" />
          <button class="btn" onclick={chooseCsv}><Icon name="folder" size={14} />{$t('common.choose_file')}</button>
          <button class="btn btn-primary" onclick={commitCsv} disabled={!csvPreview}>
            <Icon name="import" size={14} />{$t('import.commit')}
          </button>
        </div>
        {#if csvPreview}
          <div class="row wrap">
            <span class="chip chip-accent">{$t('import.games')}: {csvPreview.rows.length}</span>
            {#if csvPreview.warnings.length}
              <span class="chip chip-warning">{$t('import.warnings')}: {csvPreview.warnings.length}</span>
            {/if}
          </div>
        {/if}
      </section>
    </div>
  {:else if tab === 'export'}
    <div class="split">
      <section class="card stack">
        <h2>{$t('export.excel')}</h2>
        <p class="muted small">{$t('export.hint')}</p>
        <button class="btn btn-primary" onclick={exportExcel}><Icon name="export" size={14} />{$t('export.excel')}</button>
      </section>
      <section class="card stack">
        <h2>{$t('export.csv')}</h2>
        <p class="muted small">{$t('export.hint')}</p>
        <button class="btn btn-primary" onclick={exportCsv}><Icon name="export" size={14} />{$t('export.csv')}</button>
      </section>
    </div>
  {:else if tab === 'backup'}
    <section class="card stack">
      <div class="spread">
        <h2>{$t('data.tab_backup')}</h2>
        <button class="btn btn-primary" onclick={createBackup}><Icon name="backup" size={14} />{$t('backup.create')}</button>
      </div>
      {#if backups.length === 0}
        <p class="empty">{$t('backup.empty')}</p>
      {:else}
        {#each backups as backup (backup.path)}
          <div class="list-row">
            <Icon name="backup" size={15} />
            <div class="grow">
              <div class="mono small">{backup.file_name}</div>
              <div class="muted small">{backup.modified ?? '-'} · {fileSize(backup.size_bytes)}</div>
            </div>
            <button class="btn btn-sm" onclick={() => restoreBackup(backup)}>
              <Icon name="restore" size={13} />{$t('backup.restore')}
            </button>
          </div>
        {/each}
      {/if}
    </section>
  {:else if tab === 'activity'}
    <section class="card stack">
      <div class="spread">
        <h2>{$t('data.tab_activity')}</h2>
        <button class="btn btn-sm btn-ghost" onclick={loadActivity}><Icon name="refresh" size={13} />{$t('common.refresh')}</button>
      </div>
      {#if activity.length === 0}
        <p class="empty">{$t('activity.empty')}</p>
      {:else}
        {#each activity as entry (entry.id)}
          <div class="list-row">
            <span class="chip">{entry.aksi}</span>
            <div class="grow">
              <div class="small">{entry.detail}</div>
              <div class="muted small">{dateTime(entry.waktu)}</div>
            </div>
            {#if entry.before_json}
              <button class="btn btn-sm" onclick={() => undo(entry)}><Icon name="undo" size={13} />{$t('common.undo')}</button>
            {/if}
          </div>
        {/each}
      {/if}
    </section>
  {:else}
    <div class="split">
      <section class="card stack">
        <h2>{$t('data.tab_health')}</h2>
        {#if findings.length === 0}
          <p class="empty">{$t('health.empty')}</p>
        {:else}
          {#each findings as finding (finding.key)}
            <div class="finding">
              <span class="chip sev-{finding.severity}">{finding.severity}</span>
              <div class="grow">
                <strong>{finding.title}</strong>
                <div class="muted small">{finding.detail}</div>
              </div>
              <button class="btn btn-sm btn-ghost" onclick={() => ignore(finding)}>{$t('health.ignore')}</button>
            </div>
          {/each}
        {/if}
      </section>

      {#if stats}
        <section class="card stack">
          <h2>{$t('health.stats')}</h2>
          <div class="stat-grid">
            <div><span class="muted small">{$t('home.total_games')}</span><strong class="mono">{number(stats.total_games)}</strong></div>
            <div><span class="muted small">{$t('home.total_size')}</span><strong class="mono">{gb(stats.total_size_gb)}</strong></div>
            <div><span class="muted small">{$t('stats.average')}</span><strong class="mono">{gb(stats.average_size_gb)}</strong></div>
            <div><span class="muted small">{$t('home.completed')}</span><strong class="mono">{number(stats.completed)}</strong></div>
            <div><span class="muted small">{$t('stats.excluded')}</span><strong class="mono">{number(stats.excluded)}</strong></div>
            <div><span class="muted small">{$t('stats.eliminated')}</span><strong class="mono">{number(stats.eliminated)}</strong></div>
            <div><span class="muted small">{$t('stats.playtime')}</span><strong class="mono">{playtime(stats.total_play_seconds)}</strong></div>
            <div><span class="muted small">{$t('home.week_play')}</span><strong class="mono">{playtime(stats.week_play_seconds)}</strong></div>
          </div>
          <h3>{$t('health.top')}</h3>
          <ol class="top-list">
            {#each stats.top_games as game (game.id)}
              <li><span class="grow">{game.nama}</span><span class="mono muted">{gb(game.ukuran_gb)}</span></li>
            {/each}
          </ol>
        </section>
      {/if}
    </div>
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  h1 {
    font-size: 22px;
  }
  .split {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    gap: 10px;
    align-items: start;
  }
  .modes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 8px;
  }
  .mode {
    display: flex;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    cursor: pointer;
  }
  .mode.active {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .mode input {
    margin-top: 3px;
  }
  .warnings {
    margin: 0;
    padding: 8px 8px 8px 24px;
    background: var(--warning-soft);
    border-radius: var(--radius-sm);
    color: var(--warning);
    font-size: 12.5px;
  }
  .mini-table {
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    overflow: auto;
    max-height: 260px;
  }
  .num {
    text-align: right;
  }
  .list-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 0;
    border-bottom: 1px solid var(--line-soft);
  }
  .list-row:last-child {
    border-bottom: none;
  }
  .finding {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px;
    border: 1px solid var(--line-soft);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }
  .sev-high {
    color: var(--danger);
    background: var(--danger-soft);
    border-color: color-mix(in srgb, var(--danger) 35%, transparent);
  }
  .sev-warning {
    color: var(--warning);
    background: var(--warning-soft);
    border-color: color-mix(in srgb, var(--warning) 35%, transparent);
  }
  .stat-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
    gap: 8px;
  }
  .stat-grid > div {
    display: flex;
    flex-direction: column;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }
  .stat-grid strong {
    font-size: 16px;
  }
  .top-list {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .top-list li {
    display: flex;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid var(--line-soft);
    font-size: 13px;
  }
</style>
