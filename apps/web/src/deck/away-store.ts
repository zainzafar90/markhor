import { useSyncExternalStore } from "react";

import type { AwayEntry } from "./away-changes.ts";

/* none: nothing to show, or dismissed */
export type AwayState =
  | { kind: "none" }
  | { kind: "away"; since: number; endedAt: number; entries: readonly AwayEntry[]; cursor: number };

const NONE: AwayState = { kind: "none" };

let state: AwayState = NONE;

const listeners = new Set<() => void>();

function set(next: AwayState): void {
  state = next;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function showAway(since: number, endedAt: number, entries: readonly AwayEntry[]): void {
  set({ kind: "away", since, endedAt, entries, cursor: 0 });
}

export function dismissAway(): void {
  if (state.kind !== "none") {
    set(NONE);
  }
}

/* the next changed chat, skipping the open one; past the last, the box ends */
export function walkAway(openId: string | null): AwayEntry | null {
  if (state.kind === "none") {
    return null;
  }

  const rest = state.entries.slice(state.cursor);
  const index = rest.findIndex((entry) => entry.id !== openId);

  if (index === -1) {
    set(NONE);
    return null;
  }

  set({ ...state, cursor: state.cursor + index + 1 });

  return rest[index] ?? null;
}

export function useAway(): AwayState {
  return useSyncExternalStore(
    subscribe,
    () => state,
    () => NONE,
  );
}
