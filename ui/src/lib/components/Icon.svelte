<script lang="ts">
  let { name, size = 17 }: { name: string; size?: number } = $props();

  const paths: Record<string, string> = {
    home: 'M3 10.5 12 3l9 7.5M5 9.5V21h5v-6h4v6h5V9.5',
    collection: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
    storage: 'M3 5h18v6H3zM3 13h18v6H3zM7 8h.01M7 16h.01',
    data: 'M12 3c4.4 0 8 1.3 8 3s-3.6 3-8 3-8-1.3-8-3 3.6-3 8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6',
    settings:
      'M12 8.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7zM19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z',
    search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4',
    plus: 'M12 5v14M5 12h14',
    play: 'M7 4.5v15l13-7.5z',
    stop: 'M6 6h12v12H6z',
    trash: 'M4 7h16M9 7V5h6v2M6 7l1 13h10l1-13M10 11v6M14 11v6',
    edit: 'M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4',
    close: 'M6 6l12 12M18 6 6 18',
    export: 'M12 3v12M8 7l4-4 4 4M4 15v4h16v-4',
    import: 'M12 15V3M8 11l4 4 4-4M4 15v4h16v-4',
    backup: 'M12 3c4.4 0 8 1.3 8 3s-3.6 3-8 3-8-1.3-8-3 3.6-3 8-3zM4 6v9c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 15v3c0 1.7 3.6 3 8 3s8-1.3 8-3v-3',
    restore: 'M4 12a8 8 0 1 0 2.3-5.6M4 4v5h5',
    undo: 'M9 7 4 12l5 5M4 12h9a6 6 0 0 1 6 6',
    tag: 'M3 3h8l10 10-8 8L3 11zM7.5 7.5h.01',
    folder: 'M3 6h6l2 2h10v11H3z',
    check: 'M4 12.5 9.5 18 20 6.5',
    warning: 'M12 3 2.5 20h19zM12 9v5M12 17h.01',
    refresh: 'M20 12a8 8 0 1 1-2.3-5.6M20 4v5h-5',
    chevron: 'M9 5l7 7-7 7',
    down: 'M5 9l7 7 7-7',
    filter: 'M3 5h18l-7 8v6l-4 2v-8z',
    moon: 'M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z',
    sun: 'M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4',
    globe: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.5 2.5 3.8 5.6 3.8 9S14.5 18.5 12 21c-2.5-2.5-3.8-5.6-3.8-9S9.5 5.5 12 3z',
    gamepad: 'M6 12h4M8 10v4M15 11h.01M18 13h.01M17.3 6H6.7a4 4 0 0 0-3.9 3.1l-1 6A3 3 0 0 0 7.5 18l.9-1.5h7.2l.9 1.5a3 3 0 0 0 5.7-2.9l-1-6A4 4 0 0 0 17.3 6z',
    star: 'M12 3l2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-2.9-5.6 2.9 1.1-6.2L3 9.6l6.2-.9z',
    clock: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2',
    list: 'M4 6h16M4 12h16M4 18h16',
    external: 'M14 4h6v6M20 4l-9 9M18 14v6H4V6h6',
    keyboard: 'M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M7 14h10',
    dot: 'M12 12h.01',
  };
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.7"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={paths[name] ?? paths.dot} />
</svg>
