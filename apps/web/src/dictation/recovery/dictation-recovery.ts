import type { Notice } from "../dictation-notice.ts";

const MAX_KEPT = 10;
const NONE: readonly Notice[] = [];
const kept = new Map<string, readonly Notice[]>();
const listeners = new Map<string, Set<() => void>>();

/* words that found no draft wait here for their chat */
export function keepRecovered(conversationId: string, notice: Notice): void {
  kept.set(conversationId, [...(kept.get(conversationId) ?? NONE), notice].slice(-MAX_KEPT));
  notify(conversationId);
}

export function recoveredFor(conversationId: string): readonly Notice[] {
  return kept.get(conversationId) ?? NONE;
}

/* the oldest goes first; the rest stay */
export function dismissRecovered(conversationId: string): void {
  const rest = recoveredFor(conversationId).slice(1);

  if (rest.length === 0) {
    kept.delete(conversationId);
  } else {
    kept.set(conversationId, rest);
  }

  notify(conversationId);
}

export function subscribeRecovered(conversationId: string, listener: () => void): () => void {
  const set = listeners.get(conversationId) ?? new Set();

  set.add(listener);
  listeners.set(conversationId, set);

  return () => {
    set.delete(listener);
  };
}

function notify(conversationId: string): void {
  for (const listener of listeners.get(conversationId) ?? []) {
    listener();
  }
}
