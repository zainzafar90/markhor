import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage, type SettingStorage } from "../../settings/device-storage.ts";

export type FlagStore = {
  get(): boolean;
  /* false when this device would not keep it */
  set(value: boolean): boolean;
  subscribe(listener: () => void): () => void;
};

/* a per-device on/off preference, off until set */
export function createFlagStore(key: string, storage: () => SettingStorage | null): FlagStore {
  /* a blocked store still flips for this session */
  let unsaved: boolean | null = null;
  const store = createDeviceStore(() => unsaved ?? readKey(storage(), key) === "1");

  return {
    get: store.get,
    subscribe: store.subscribe,
    set(next) {
      const saved = writeKey(storage(), key, next ? "1" : null);

      unsaved = saved ? null : next;
      store.refresh();

      return saved;
    },
  };
}

export function useFlag(store: FlagStore): boolean {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}

export const codeWrapFlag = createFlagStore("markhor.code-wrap", deviceStorage);

export const singleDollarFlag = createFlagStore("markhor.math-single-dollar", deviceStorage);
