import { useSyncExternalStore } from "react";

export type PrTarget = { number: number; head: string | null };

const targets = new Map<string, PrTarget>();
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function setPrTarget(conversationId: string, target: PrTarget): void {
  targets.set(conversationId, target);
  listeners.forEach((listener) => listener());
}

export function usePrTarget(conversationId: string): PrTarget | null {
  return useSyncExternalStore(
    subscribe,
    () => targets.get(conversationId) ?? null,
    () => null,
  );
}
