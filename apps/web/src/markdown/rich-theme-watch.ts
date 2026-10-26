import { useSyncExternalStore } from "react";

import { readTheme, type ThemeRead } from "./rich-theme-read.ts";

const listeners = new Set<() => void>();

let version = 0;

let watching = false;

function bump(): void {
  version += 1;
  listeners.forEach((listener) => listener());
}

/* the root's attributes carry the theme; the media query carries "system" */
function watch(): void {
  if (watching) {
    return;
  }

  watching = true;
  new MutationObserver(bump).observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme", "style", "class"],
  });
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", bump);
}

function subscribe(listener: () => void): () => void {
  watch();
  listeners.add(listener);

  return () => listeners.delete(listener);
}

let read: { version: number; theme: ThemeRead } | null = null;

/* one probe per theme change, shared by every diagram */
function currentTheme(): ThemeRead {
  if (read?.version !== version) {
    read = { version, theme: readTheme(document) };
  }

  return read.theme;
}

export function useDiagramTheme(): ThemeRead {
  return useSyncExternalStore(subscribe, currentTheme);
}
