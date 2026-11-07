import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";
import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import type { WorkMode } from "./turn-fold.ts";

const OPEN_KEY = "markhor.chat.work-open";

/* unreadable storage means folded */
export function readWorkMode(storage: SettingStorage | null): WorkMode {
  return readKey(storage, OPEN_KEY) === "1" ? "open" : "folded";
}

const store = createDeviceStore(() => readWorkMode(deviceStorage()));

export function saveWorkMode(storage: SettingStorage | null, mode: WorkMode): boolean {
  const saved = writeKey(storage, OPEN_KEY, mode === "open" ? "1" : null);

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function useWorkMode(): WorkMode {
  return useSyncExternalStore(store.subscribe, store.get);
}
