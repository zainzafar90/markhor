import { useSyncExternalStore } from "react";

import { sideChoice } from "./side-chat-model.ts";

let side: string | null = null;
const listeners = new Set<() => void>();

function set(next: string | null): void {
  if (next !== side) {
    side = next;
    listeners.forEach((listener) => listener());
  }
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export const sideChat = {
  open: (selected: string | null, id: string): void => set(sideChoice(selected, id)),
  close: (): void => set(null),
  get: (): string | null => side,
};

export function useSideChat(): string | null {
  return useSyncExternalStore(subscribe, sideChat.get);
}
