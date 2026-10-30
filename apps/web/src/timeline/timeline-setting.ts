import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../settings/device-storage.ts";
import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";

const HIDDEN_KEY = "markhor.timeline.hidden";

/* unreadable storage means shown */
export function readTimelineShown(storage: SettingStorage | null): boolean {
  return readKey(storage, HIDDEN_KEY) !== "1";
}

const store = createDeviceStore(() => readTimelineShown(deviceStorage()));

export function saveTimelineShown(storage: SettingStorage | null, shown: boolean): boolean {
  const saved = writeKey(storage, HIDDEN_KEY, shown ? null : "1");

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function useTimelineShown(): boolean {
  return useSyncExternalStore(store.subscribe, store.get);
}
