import { useSyncExternalStore } from "react";

import { deviceStorage, type SettingStorage } from "./code-run-setting.ts";

export type FlagStore = {
  get(): boolean;
  /* false when this device would not keep it */
  set(value: boolean): boolean;
  subscribe(listener: () => void): () => void;
};

/* a per-device on/off preference, off until set */
export function createFlagStore(key: string, storage: () => SettingStorage | null): FlagStore {
  const listeners = new Set<() => void>();
  let value: boolean | null = null;

  function read(): boolean {
    try {
      return storage()?.getItem(key) === "1";
    } catch {
      /* blocked storage: off, and set() reports the lost save */
      return false;
    }
  }

  function save(next: boolean): boolean {
    const target = storage();

    if (target === null) {
      return false;
    }

    try {
      if (next) {
        target.setItem(key, "1");
      } else {
        target.removeItem(key);
      }

      return true;
    } catch {
      return false;
    }
  }

  return {
    get() {
      value ??= read();

      return value;
    },
    set(next) {
      const saved = save(next);

      value = next;
      listeners.forEach((listener) => listener());

      return saved;
    },
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
  };
}

export function useFlag(store: FlagStore): boolean {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}

export const codeWrapFlag = createFlagStore("zenro.code-wrap", deviceStorage);

export const singleDollarFlag = createFlagStore("zenro.math-single-dollar", deviceStorage);
