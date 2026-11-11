import { useSyncExternalStore } from "react";

import { deviceStorage } from "../../settings/device-storage.ts";
import { withAdded, withPinToggled, withRemoved, withSent } from "./quick-edit.ts";
import { EMPTY_STATE, normalizeReply, type QuickState, type ReplyStats } from "./quick-rank.ts";

const KEY = "markhor.quick-replies.v1";
const listeners = new Set<() => void>();
let state: QuickState | null = null;

function texts(value: unknown): string[] {
  return Array.isArray(value)
    ? value.flatMap((each) => (typeof each === "string" ? (normalizeReply(each) ?? []) : []))
    : [];
}

function stats(value: unknown): Record<string, ReplyStats> {
  const counts: Record<string, ReplyStats> = {};

  for (const [text, each] of Object.entries(
    value !== null && typeof value === "object" ? value : {},
  )) {
    const { n, at } = each as Partial<ReplyStats>;

    if (normalizeReply(text) === text && Number.isFinite(n) && Number.isFinite(at)) {
      counts[text] = { n: n as number, at: at as number };
    }
  }

  return counts;
}

/* untrusted: another tab or version wrote it */
export function parseQuickState(raw: string | null): QuickState {
  try {
    const value = JSON.parse(raw ?? "null") as Partial<Record<keyof QuickState, unknown>> | null;

    return value === null
      ? EMPTY_STATE
      : { counts: stats(value.counts), pinned: texts(value.pinned), hidden: texts(value.hidden) };
  } catch {
    return EMPTY_STATE;
  }
}

function current(): QuickState {
  state ??= parseQuickState(deviceStorage()?.getItem(KEY) ?? null);

  return state;
}

function update(next: QuickState): void {
  state = next;

  try {
    deviceStorage()?.setItem(KEY, JSON.stringify(next));
  } catch (failure) {
    console.error("markhor: could not save quick replies", failure);
  }

  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function useQuickState(): QuickState {
  return useSyncExternalStore(subscribe, current);
}

/* counted on send, never on render */
export function recordSent(text: string): void {
  const next = withSent(current(), text, Date.now());

  if (next !== current()) {
    update(next);
  }
}

export const togglePin = (text: string): void => update(withPinToggled(current(), text));
export const removeReply = (text: string): void => update(withRemoved(current(), text));
export const addReply = (text: string): void => update(withAdded(current(), text));
