import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";
import { parseProjectOrder } from "../sidebar-project-order.ts";

export const PROJECT_PINS_KEY = "markhor.sidebar.project-pins";
const MAX_PINS = 100;

const store = createDeviceStore(() =>
  parseProjectOrder(readKey(deviceStorage(), PROJECT_PINS_KEY)),
);

export function toggledPins(pins: readonly string[], key: string): string[] {
  return pins.includes(key) ? pins.filter((pin) => pin !== key) : [...pins, key].slice(-MAX_PINS);
}

export function pinnedFirst<T extends { key: string }>(
  items: readonly T[],
  pins: readonly string[],
): T[] {
  return [
    ...items.filter((item) => pins.includes(item.key)),
    ...items.filter((item) => !pins.includes(item.key)),
  ];
}

/* false when the device refused to save */
export function toggleProjectPin(key: string): boolean {
  const next = toggledPins(store.get(), key);
  const saved = writeKey(
    deviceStorage(),
    PROJECT_PINS_KEY,
    next.length === 0 ? null : JSON.stringify(next),
  );

  store.refresh();

  return saved;
}

export function useProjectPins(): readonly string[] {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}
