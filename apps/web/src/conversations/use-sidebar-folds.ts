import { useCallback, useState } from "react";

import type { SidebarFolds } from "./sidebar-items.ts";

const STORAGE_KEY = "markhor.sidebar.folds.v1";

/* stored key name kept for saved folds */
type StoredFolds = { collapsed: string[]; settledOpen: string[] };

function isStringList(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === "string");
}

/* storage can throw in private windows */
function readFolds(): SidebarFolds {
  try {
    const parsed: unknown = JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? "null");

    if (
      typeof parsed === "object" &&
      parsed !== null &&
      "collapsed" in parsed &&
      "settledOpen" in parsed
    ) {
      const { collapsed, settledOpen: shelvedOpen } = parsed;

      if (isStringList(collapsed) && isStringList(shelvedOpen)) {
        return { collapsed: new Set(collapsed), shelvedOpen: new Set(shelvedOpen) };
      }
    }
  } catch (error) {
    console.warn("markhor: sidebar folds unreadable", error);
  }

  return { collapsed: new Set(), shelvedOpen: new Set() };
}

function writeFolds(folds: SidebarFolds): void {
  const stored: StoredFolds = {
    collapsed: [...folds.collapsed],
    settledOpen: [...folds.shelvedOpen],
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
  setShelvedOpen(key: string, open: boolean): void;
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
  const setShelvedOpen = useCallback(
    (key: string, open: boolean) =>
      update((current) => ({ ...current, shelvedOpen: toggled(current.shelvedOpen, key, open) })),
    [update],
  );

  return { folds, setCollapsed, setShelvedOpen };
}
