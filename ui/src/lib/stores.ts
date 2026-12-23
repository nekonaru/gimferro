import { writable } from 'svelte/store';

export type ToastKind = 'ok' | 'error' | 'info';

export interface Toast {
  id: number;
  kind: ToastKind;
  text: string;
}

export const toasts = writable<Toast[]>([]);
let counter = 0;

export function dismissToast(id: number) {
  toasts.update((list) => list.filter((toast) => toast.id !== id));
}

export function notify(kind: ToastKind, text: string, timeout = 4200) {
  const id = ++counter;
  toasts.update((list) => [...list, { id, kind, text }]);
  window.setTimeout(() => dismissToast(id), timeout);
}
