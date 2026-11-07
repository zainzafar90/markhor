import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";
import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";

const OLDER_KEY = "markhor.model-picker.older";

/* unreadable storage means collapsed */
export function readOlderOpen(storage: SettingStorage | null): boolean {
  return readKey(storage, OLDER_KEY) === "open";
}

const store = createDeviceStore(() => readOlderOpen(deviceStorage()));

export function saveOlderOpen(storage: SettingStorage | null, open: boolean): boolean {
  const saved = writeKey(storage, OLDER_KEY, open ? "open" : null);

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function useOlderOpen(): boolean {
  return useSyncExternalStore(store.subscribe, store.get);
}

export function toggleOlderOpen(): void {
  saveOlderOpen(deviceStorage(), !store.get());
}
