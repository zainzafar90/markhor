import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "../markdown/code-run-setting.ts";
import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import type { SteerMode } from "./steer-gate.ts";

const MODE_KEY = "zenro.steer.mode";

/* unreadable storage means the default, queue */
export function readSteerMode(storage: SettingStorage | null): SteerMode {
  return readKey(storage, MODE_KEY) === "steer" ? "steer" : "queue";
}

const store = createDeviceStore(() => readSteerMode(deviceStorage()));

export function saveSteerMode(storage: SettingStorage | null, mode: SteerMode): boolean {
  const saved = writeKey(storage, MODE_KEY, mode === "queue" ? null : mode);

  if (saved) {
    store.refresh();
  }

  return saved;
}

export function useSteerMode(): SteerMode {
  return useSyncExternalStore(store.subscribe, store.get);
}
