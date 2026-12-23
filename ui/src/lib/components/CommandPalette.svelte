<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../api';
  import { t } from '../i18n';
  import type { Game } from '../types';
  import Icon from './Icon.svelte';

  let {
    onclose,
    onNavigate,
    onAddGame,
    onOpenGame,
    onBackup,
    onToggleTheme,
    onToggleLanguage,
  }: {
    onclose: () => void;
    onNavigate: (page: string) => void;
    onAddGame: () => void;
    onOpenGame: (game: Game) => void;
    onBackup: () => void;
    onToggleTheme: () => void;
    onToggleLanguage: () => void;
  } = $props();

  let query = $state('');
  let games = $state<Game[]>([]);
  let index = $state(0);
  let input = $state<HTMLInputElement | null>(null);

  const commands = $derived([
    { id: 'nav-home', label: $t('nav.home'), icon: 'home', run: () => onNavigate('beranda') },
    { id: 'nav-collection', label: $t('nav.collection'), icon: 'collection', run: () => onNavigate('koleksi') },
    { id: 'nav-storage', label: $t('nav.storage'), icon: 'storage', run: () => onNavigate('storage') },
    { id: 'nav-data', label: $t('nav.data'), icon: 'data', run: () => onNavigate('data') },
    { id: 'nav-settings', label: $t('nav.settings'), icon: 'settings', run: () => onNavigate('pengaturan') },
    { id: 'add-game', label: $t('home.add_game'), icon: 'plus', run: onAddGame },
    { id: 'import-excel', label: $t('home.import'), icon: 'import', run: () => onNavigate('data') },
    { id: 'export-excel', label: $t('export.excel'), icon: 'export', run: () => onNavigate('data') },
    { id: 'backup', label: $t('home.backup'), icon: 'backup', run: onBackup },
    { id: 'theme', label: $t('settings.theme'), icon: 'moon', run: onToggleTheme },
    { id: 'language', label: $t('settings.language'), icon: 'globe', run: onToggleLanguage },
  ]);

  const filteredCommands = $derived(
    commands.filter((command) => command.label.toLowerCase().includes(query.trim().toLowerCase())),
  );
  const items = $derived([
    ...filteredCommands.map((command) => ({ kind: 'command' as const, command })),
    ...games.map((game) => ({ kind: 'game' as const, game })),
  ]);

  $effect(() => {
    query;
    index = 0;
  });

  $effect(() => {
    const value = query;
    const timer = window.setTimeout(() => void search(value), 140);
    return () => window.clearTimeout(timer);
  });

  onMount(() => input?.focus());

  async function search(value: string) {
    try {
      games = await api.listGames({
        search: value.trim() || null,
        sort: value.trim() ? 'nama' : 'ditambahkan',
        direction: value.trim() ? 'asc' : 'desc',
        limit: 6,
      });
    } catch {
      games = [];
    }
  }

  function run(item: (typeof items)[number]) {
    if (item.kind === 'command') item.command.run();
    else onOpenGame(item.game);
    onclose();
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      onclose();
    } else if (event.key === 'ArrowDown') {
      event.preventDefault();
      index = Math.min(index + 1, items.length - 1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      index = Math.max(index - 1, 0);
    } else if (event.key === 'Enter') {
      const item = items[index];
      if (item) run(item);
    }
  }
</script>

<div class="overlay" role="presentation" onclick={onclose}>
  <div
    class="palette"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    onclick={(event) => event.stopPropagation()}
    onkeydown={(event) => event.stopPropagation()}
  >
    <div class="search-row">
      <Icon name="search" size={16} />
      <input
        bind:this={input}
        class="search"
        bind:value={query}
        placeholder={$t('palette.placeholder')}
        onkeydown={onkeydown}
      />
      <span class="kbd">Esc</span>
    </div>

    <div class="results">
      {#if items.length === 0}
        <p class="empty">{$t('palette.empty')}</p>
      {:else}
        {#if filteredCommands.length}
          <div class="group-title">{$t('palette.commands')}</div>
          {#each filteredCommands as command, i (command.id)}
            <button class={index === i ? 'item active' : 'item'} onclick={() => run({ kind: 'command', command })} onmouseenter={() => (index = i)}>
              <Icon name={command.icon} size={15} />
              <span>{command.label}</span>
            </button>
          {/each}
        {/if}
        {#if games.length}
          <div class="group-title">{$t('palette.games')}</div>
          {#each games as game, i (game.id)}
            <button class={index === filteredCommands.length + i ? 'item active' : 'item'} onclick={() => run({ kind: 'game', game })} onmouseenter={() => (index = filteredCommands.length + i)}>
              <Icon name="gamepad" size={15} />
              <span class="grow">{game.nama}</span>
              <span class="muted small mono">{game.ukuran_gb.toFixed(1)} GB</span>
            </button>
          {/each}
        {/if}
      {/if}
    </div>

    <footer>{$t('palette.hint')}</footer>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(2px);
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding: 12vh 20px 20px;
    z-index: 80;
  }
  .palette {
    width: 100%;
    max-width: 620px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  .search-row {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--line);
    color: var(--muted);
  }
  .search {
    flex: 1;
    background: none;
    border: none;
    outline: none;
    font-size: 15px;
  }
  .results {
    max-height: 46vh;
    overflow: auto;
    padding: 6px;
  }
  .group-title {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--muted);
    font-weight: 700;
    padding: 8px 10px 4px;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    color: var(--text);
  }
  .item.active {
    background: var(--accent-soft);
    color: var(--accent);
  }
  footer {
    border-top: 1px solid var(--line);
    padding: 7px 14px;
    color: var(--muted);
    font-size: 11.5px;
  }
</style>
