import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../settings/device-setting-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";

export type EnumSetting<T extends string> = {
  parse(raw: string | null): T;
  get(): T;
  subscribe(listener: () => void): () => void;
  /* false when the device refused to save */
  set(next: T): boolean;
  use(): T;
};

/* one device value out of a fixed list; unknown reads as the fallback */
export function createEnumSetting<T extends string>(
  key: string,
  values: readonly T[],
  fallback: T,
): EnumSetting<T> {
  const parse = (raw: string | null): T => values.find((value) => value === raw) ?? fallback;
  const store = createDeviceStore(() => parse(readKey(deviceStorage(), key)));

  return {
    parse,
    get: store.get,
    subscribe: store.subscribe,
    set(next) {
      const saved = writeKey(deviceStorage(), key, next === fallback ? null : next);

      store.refresh();

      return saved;
    },
    use: () => useSyncExternalStore(store.subscribe, store.get, store.get),
  };
}
