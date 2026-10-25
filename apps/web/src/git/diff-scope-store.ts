import { useSyncExternalStore } from "react";

import { ALL_SCOPE, type DiffScope } from "./diff-scope.ts";

/* per chat, kept while the page is open; other devices pick their own */
const scopes = new Map<string, DiffScope>();
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function setDiffScope(conversationId: string, scope: DiffScope): void {
  scopes.set(conversationId, scope);
  listeners.forEach((listener) => listener());
}

export function diffScopeOf(conversationId: string): DiffScope {
  return scopes.get(conversationId) ?? ALL_SCOPE;
}

export function useDiffScope(conversationId: string): DiffScope {
  return useSyncExternalStore(
    subscribe,
    () => diffScopeOf(conversationId),
    () => ALL_SCOPE,
  );
}
