import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";

const KEY = "zenro.deck-slots";

/* anything that is not a list of strings reads as no order */
export function parseSlots(raw: string | null): string[] {
  if (raw === null) {
    return [];
  }

  try {
    const value: unknown = JSON.parse(raw);

    return Array.isArray(value) ? value.filter((item) => typeof item === "string") : [];
  } catch {
    return [];
  }
}

const store = createDeviceStore(() => parseSlots(readKey(deviceStorage(), KEY)));

export function saveDeckSlots(slots: readonly string[]): void {
  if (!writeKey(deviceStorage(), KEY, JSON.stringify(slots))) {
    console.warn("zenro: deck order not saved");
  }

  store.refresh();
}

export function useDeckSlots(): readonly string[] {
  return useSyncExternalStore(store.subscribe, store.get);
}
