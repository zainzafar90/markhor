import { useSyncExternalStore } from "react";

const KEY = "markhorHistoryIndex";

export type Position = { index: number; last: number };

export function indexOfState(state: unknown): number {
  const value = typeof state === "object" && state !== null ? Reflect.get(state, KEY) : undefined;

  return typeof value === "number" && Number.isInteger(value) && value > 0 ? value : 0;
}

export function stampState(state: unknown, index: number): object {
  const base = typeof state === "object" && state !== null ? state : {};

  return { ...base, [KEY]: index };
}

/* a push drops every forward entry */
export function afterPush(position: Position): Position {
  const index = position.index + 1;

  return { index, last: index };
}

export function afterPop(position: Position, state: unknown): Position {
  const index = indexOfState(state);

  return { index, last: Math.max(position.last, index) };
}

export function canGoBack(position: Position): boolean {
  return position.index > 0;
}

export function canGoForward(position: Position): boolean {
  return position.index < position.last;
}

let position: Position = { index: 0, last: 0 };
let installed = false;
const listeners = new Set<() => void>();

function move(next: Position): void {
  if (next.index === position.index && next.last === position.last) {
    return;
  }

  position = next;
  saveLast(next.last);
  listeners.forEach((listener) => listener());
}

const LAST_KEY = "markhor.history.last";

function readLast(): number {
  try {
    return Number(sessionStorage.getItem(LAST_KEY)) || 0;
  } catch {
    return 0;
  }
}

function saveLast(last: number): void {
  try {
    sessionStorage.setItem(LAST_KEY, String(last));
  } catch (error) {
    console.warn("history: cannot keep the forward position", error);
  }
}

/* a reload keeps the index in the entry; the tab keeps how far forward goes */
export function trackHistory(): void {
  if (installed) {
    return;
  }

  installed = true;

  const index = indexOfState(window.history.state);
  const push = window.history.pushState.bind(window.history);

  position = { index, last: Math.max(index, readLast()) };
  window.history.pushState = (state, title, url) => {
    const next = afterPush(position);

    push(stampState(state, next.index), title, url);
    move(next);
  };
  window.addEventListener("popstate", () => move(afterPop(position, window.history.state)));
}

export function goBack(): void {
  window.history.back();
}

export function goForward(): void {
  window.history.forward();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

export function useHistoryPosition(): Position {
  return useSyncExternalStore(subscribe, () => position);
}
