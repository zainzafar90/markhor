import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../markdown/code-run-setting.ts";

const HIDDEN_KEY = "zenro.timeline.hidden";

const listeners = new Set<() => void>();

/* unreadable storage means shown */
export function readTimelineShown(storage: SettingStorage | null): boolean {
  try {
    return storage?.getItem(HIDDEN_KEY) !== "1";
  } catch {
    return true;
  }
}

export function saveTimelineShown(storage: SettingStorage | null, shown: boolean): boolean {
  if (storage === null) {
    return false;
  }

  try {
    if (shown) {
      storage.removeItem(HIDDEN_KEY);
    } else {
      storage.setItem(HIDDEN_KEY, "1");
    }
  } catch {
    return false;
  }

  listeners.forEach((listener) => listener());
  return true;
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  window.addEventListener("storage", listener);

  return () => {
    listeners.delete(listener);
    window.removeEventListener("storage", listener);
  };
}

export function useTimelineShown(): boolean {
  return useSyncExternalStore(subscribe, () => readTimelineShown(deviceStorage()));
}
