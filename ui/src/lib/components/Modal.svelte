<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    title = '',
    width = '640px',
    onclose,
    children,
  }: {
    title?: string;
    width?: string;
    onclose: () => void;
    children: Snippet;
  } = $props();

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.stopPropagation();
      onclose();
    }
  }
</script>

<svelte:window onkeydown={onkeydown} />

<div class="overlay" role="presentation" onclick={onclose}>
  <div
    class="modal"
    style="max-width:{width}"
    role="dialog"
    aria-modal="true"
    aria-label={title}
    tabindex="-1"
    onclick={(event) => event.stopPropagation()}
    onkeydown={(event) => event.stopPropagation()}
  >
    <header>
      <h2>{title}</h2>
      <button class="btn btn-ghost btn-icon" onclick={onclose} aria-label="Tutup">
        <Icon name="close" size={16} />
      </button>
    </header>
    <div class="body">
      {@render children()}
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(2px);
    display: grid;
    place-items: center;
    padding: 24px;
    z-index: 50;
  }
  .modal {
    width: 100%;
    max-height: calc(100vh - 48px);
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 13px 16px;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    font-size: 15px;
  }
  .body {
    padding: 16px;
    overflow: auto;
  }
</style>
