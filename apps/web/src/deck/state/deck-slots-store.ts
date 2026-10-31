import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";
import { reorderSlots } from "./deck-slot-order.ts";

const KEY = "markhor.deck-slots";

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

let unsaved: readonly string[] | null = null;

const store = createDeviceStore(() => unsaved ?? parseSlots(readKey(deviceStorage(), KEY)));

function writeSlots(slots: readonly string[]): void {
  if (!writeKey(deviceStorage(), KEY, JSON.stringify(slots))) {
    unsaved = slots;
    console.warn("markhor: deck order not saved");
  } else {
    unsaved = null;
  }

  store.refresh();
}

export function saveDeckSlots(slots: readonly string[]): void {
  writeSlots(reorderSlots(store.get(), slots));
}

export function rememberDeckSlots(keys: readonly string[]): void {
  const saved = store.get();
  const next = [...new Set([...saved, ...keys])];

  if (next.length !== saved.length) {
    writeSlots(next);
  }
}

export function useDeckSlots(): readonly string[] {
  return useSyncExternalStore(store.subscribe, store.get);
}
