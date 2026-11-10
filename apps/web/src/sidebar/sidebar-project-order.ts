import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";

export const PROJECT_ORDER_KEY = "markhor.sidebar.project-order";
const MAX_KEYS = 500;

export function parseProjectOrder(raw: string | null): readonly string[] {
  try {
    const parsed: unknown = JSON.parse(raw ?? "[]");

    if (Array.isArray(parsed) && parsed.every((key) => typeof key === "string")) {
      return parsed.slice(0, MAX_KEYS);
    }
  } catch {
    /* unreadable order reads as default */
  }

  return [];
}

const store = createDeviceStore(() =>
  parseProjectOrder(readKey(deviceStorage(), PROJECT_ORDER_KEY)),
);

/* false when the device refused to save */
export function saveProjectOrder(keys: readonly string[]): boolean {
  const saved = writeKey(
    deviceStorage(),
    PROJECT_ORDER_KEY,
    keys.length === 0 ? null : JSON.stringify(keys.slice(0, MAX_KEYS)),
  );

  store.refresh();

  return saved;
}

export function useProjectOrder(): readonly string[] {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}
