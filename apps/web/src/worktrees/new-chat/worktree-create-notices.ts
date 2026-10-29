import { useSyncExternalStore } from "react";

const notices = new Map<string, string>();

const listeners = new Set<() => void>();

/* quiet one-liners about a new worktree chat */
export function setCreateNotice(conversationId: string, text: string): void {
  notices.set(conversationId, text);
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function useCreateNotice(conversationId: string): string | null {
  return useSyncExternalStore(subscribe, () => notices.get(conversationId) ?? null);
}
