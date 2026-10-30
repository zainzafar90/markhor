import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";

export const ROUNDNESS_KEY = "markhor.roundness";

export const ROUNDNESS_VALUES = ["sharp", "soft", "round"] as const;

export type Roundness = (typeof ROUNDNESS_VALUES)[number];

const DEFAULT_ROUNDNESS: Roundness = "round";

/* anything unrecognised reads as the default */
export function parseRoundness(raw: string | null): Roundness {
  return ROUNDNESS_VALUES.find((value) => value === raw) ?? DEFAULT_ROUNDNESS;
}

/* a blocked store still changes for this session */
let unsaved: Roundness | null = null;

const store = createDeviceStore(() => ({
  value: unsaved ?? parseRoundness(readKey(deviceStorage(), ROUNDNESS_KEY)),
  unsaved: unsaved !== null,
}));

let following = false;

function applyRoundness(value: Roundness): void {
  document.documentElement.setAttribute("data-roundness", value);
}

export function applySavedRoundness(): void {
  if (!following) {
    following = true;
    store.subscribe(() => applyRoundness(store.get().value));
  }

  applyRoundness(store.get().value);
}

export const roundnessState = store.get;

export function setRoundness(next: Roundness): boolean {
  const saved = writeKey(deviceStorage(), ROUNDNESS_KEY, next);

  unsaved = saved ? null : next;
  store.refresh();

  return saved;
}

export function useRoundnessState(): { value: Roundness; unsaved: boolean } {
  return useSyncExternalStore(store.subscribe, roundnessState, roundnessState);
}
