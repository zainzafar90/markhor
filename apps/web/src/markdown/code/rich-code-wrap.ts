import type { FlagStore } from "../rich/rich-flag-store.ts";

export function createCodeWrapStore(preference: FlagStore): FlagStore {
  let value = preference.get();
  const listeners = new Set<() => void>();

  return {
    get: () => value,
    set(next) {
      value = next;
      listeners.forEach((listener) => listener());

      return preference.set(next);
    },
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
  };
}
