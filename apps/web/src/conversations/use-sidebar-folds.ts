import { useCallback, useState } from "react";

import type { SidebarFolds } from "./sidebar-items.ts";

const STORAGE_KEY = "markhor.sidebar.folds.v1";

type StoredFolds = { collapsed: string[]; settledOpen: string[] };

function isStringList(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === "string");
}

/* storage can throw in private windows; folds are a convenience */
function readFolds(): SidebarFolds {
  try {
    const parsed: unknown = JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? "null");

    if (
      typeof parsed === "object" &&
      parsed !== null &&
      "collapsed" in parsed &&
      "settledOpen" in parsed
    ) {
      const { collapsed, settledOpen } = parsed;

      if (isStringList(collapsed) && isStringList(settledOpen)) {
        return { collapsed: new Set(collapsed), settledOpen: new Set(settledOpen) };
      }
    }
  } catch (error) {
    console.warn("markhor: sidebar folds unreadable", error);
  }

  return { collapsed: new Set(), settledOpen: new Set() };
}

function writeFolds(folds: SidebarFolds): void {
  const stored: StoredFolds = {
    collapsed: [...folds.collapsed],
    settledOpen: [...folds.settledOpen],
  };

  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(stored));
  } catch (error) {
    console.warn("markhor: sidebar folds not saved", error);
  }
}

function toggled(set: ReadonlySet<string>, key: string, on: boolean): Set<string> {
  const next = new Set(set);

  if (on) {
    next.add(key);
  } else {
    next.delete(key);
  }

  return next;
}

export type FoldControls = {
  folds: SidebarFolds;
  setCollapsed(key: string, collapsed: boolean): void;
  setSettledOpen(key: string, open: boolean): void;
};

export function useSidebarFolds(): FoldControls {
  const [folds, setFolds] = useState(readFolds);

  const update = useCallback((change: (folds: SidebarFolds) => SidebarFolds) => {
    setFolds((current) => {
      const next = change(current);

      writeFolds(next);
      return next;
    });
  }, []);

  const setCollapsed = useCallback(
    (key: string, collapsed: boolean) =>
      update((current) => ({ ...current, collapsed: toggled(current.collapsed, key, collapsed) })),
    [update],
  );
  const setSettledOpen = useCallback(
    (key: string, open: boolean) =>
      update((current) => ({ ...current, settledOpen: toggled(current.settledOpen, key, open) })),
    [update],
  );

  return { folds, setCollapsed, setSettledOpen };
}
