import { useSyncExternalStore } from "react";

import { useDrawerScope } from "./use-shell-width.ts";

const KEY = "markhor.sidebar.collapsed";

export function parseCollapsed(raw: string | null): boolean {
  return raw === "1";
}

function readStored(): boolean {
  try {
    return parseCollapsed(window.localStorage.getItem(KEY));
  } catch {
    return false;
  }
}

let collapsed: boolean | null = null;
const listeners = new Set<() => void>();

function current(): boolean {
  collapsed ??= readStored();

  return collapsed;
}

export function toggleSidebarCollapsed(): void {
  collapsed = !current();

  try {
    window.localStorage.setItem(KEY, collapsed ? "1" : "0");
  } catch {
    /* the choice lasts until reload */
  }

  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

/* the column hides by choice; below 1024px it is always a drawer */
export function useSidebarHidden(): boolean {
  const byChoice = useSyncExternalStore(subscribe, current);
  const scope = useDrawerScope();

  return byChoice || scope !== null;
}
