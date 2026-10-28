import { useSyncExternalStore } from "react";

import type { AwayEntry } from "./away-changes.ts";
import { reasonRank } from "./away-reason.ts";

/* none: nothing to show, or dismissed */
export type AwayState =
  | { kind: "none" }
  | { kind: "away"; since: number; endedAt: number; entries: readonly AwayEntry[]; cursor: number };

const NONE: AwayState = { kind: "none" };

let state: AwayState = NONE;

let lastShown: { since: number; endedAt: number } | null = null;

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
  lastShown = { since, endedAt };
  set({ kind: "away", since, endedAt, entries, cursor: 0 });
}

export function reconcileAway(since: number, endedAt: number, entries: readonly AwayEntry[]): void {
  const sameBreak = lastShown?.since === since && lastShown.endedAt === endedAt;

  if (!sameBreak) {
    if (entries.length > 0) {
      showAway(since, endedAt, entries);
    }

    return;
  }

  if (state.kind === "none") {
    return;
  }

  const merged = new Map([...entries, ...state.entries].map((entry) => [entry.key, entry]));

  entries.forEach((entry) => merged.set(entry.key, entry));

  const visited = state.entries.slice(0, state.cursor);
  const visitedKeys = new Set(visited.map((entry) => entry.key));
  const rest = [...merged.values()]
    .filter((entry) => !visitedKeys.has(entry.key))
    .toSorted((left, right) => reasonRank(left.reason) - reasonRank(right.reason));
  const next = [...visited, ...rest];
  const previousEntries = state.entries;

  if (
    next.length === previousEntries.length &&
    next.every((entry, index) => {
      const previous = previousEntries[index];

      return previous?.key === entry.key && previous.reason === entry.reason;
    })
  ) {
    return;
  }

  set({ ...state, entries: next });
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
