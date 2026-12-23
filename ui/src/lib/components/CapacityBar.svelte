<script lang="ts">
  import type { StorageSummary } from '../types';
  import { gb } from '../format';
  import Icon from './Icon.svelte';

  let {
    summary,
    compact = false,
    onopen,
  }: {
    summary: StorageSummary;
    compact?: boolean;
    onopen?: () => void;
  } = $props();

  const percent = $derived(
    summary.progress === null ? 0 : Math.round(summary.progress * 100),
  );
  const limit = $derived(summary.storage.batas_gb ?? summary.storage.kapasitas_gb);
</script>

<div class={['capacity', compact && 'compact', onopen && 'clickable']}>
  <div class="head">
    <button class="title" onclick={() => onopen?.()} disabled={!onopen}>
      <Icon name="storage" size={15} />
      <span class="name">{summary.storage.nama}</span>
    </button>
    <span class="type">{summary.storage.tipe.replaceAll('_', ' ')}</span>
    {#if summary.over_limit}
      <span class="chip chip-danger">Melebihi batas</span>
    {:else if limit !== null}
      <span class="chip">Dalam batas</span>
    {:else}
      <span class="chip">Tanpa batas</span>
    {/if}
  </div>

  <div class={summary.over_limit ? 'progress over' : 'progress'}>
    <span style="width:{percent}%"></span>
  </div>

  <div class="meta">
    <span class="mono">{gb(summary.total_gb)}</span>
    <span class="muted">/ {limit === null ? 'tanpa batas' : gb(limit, 0)}</span>
    <span class="spacer"></span>
    <span class="muted">{summary.game_count} game</span>
    {#if summary.remaining_gb !== null}
      <span class={summary.remaining_gb < 0 ? 'mono neg' : 'mono'}>
        sisa {gb(summary.remaining_gb)}
      </span>
    {/if}
  </div>
</div>

<style>
  .capacity {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }
  .compact {
    padding: 9px 10px;
    gap: 6px;
  }
  .clickable:hover {
    border-color: color-mix(in srgb, var(--accent) 40%, var(--line));
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .title {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: none;
    border: none;
    padding: 0;
    color: var(--text);
    font-weight: 600;
    min-width: 0;
  }
  .title:disabled {
    cursor: default;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .type {
    font-size: 11px;
    color: var(--muted);
    text-transform: capitalize;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    color: var(--text-dim);
    flex-wrap: wrap;
  }
  .spacer {
    flex: 1;
  }
  .neg {
    color: var(--danger);
  }
</style>
