import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";

const KEY = "markhor.shelve.kept";

type ChatRef = { envKey: string; id: string };

export function parseKept(raw: string | null): ReadonlySet<string> {
  if (raw === null) {
    return new Set();
  }

  try {
    const value: unknown = JSON.parse(raw);

    return new Set(Array.isArray(value) ? value.filter((item) => typeof item === "string") : []);
  } catch {
    return new Set();
  }
}

export function keptKey(row: ChatRef): string {
  return `${row.envKey}:${row.id}`;
}

const store = createDeviceStore(() => parseKept(readKey(deviceStorage(), KEY)));

/* false when the device refused to save */
export function setKept(row: ChatRef, kept: boolean): boolean {
  const next = new Set(store.get());

  if (kept) {
    next.add(keptKey(row));
  } else {
    next.delete(keptKey(row));
  }

  const saved = writeKey(deviceStorage(), KEY, next.size === 0 ? null : JSON.stringify([...next]));

  store.refresh();

  return saved;
}

export function useKeptChats(): ReadonlySet<string> {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}

export function currentKeptChats(): ReadonlySet<string> {
  return store.get();
}
