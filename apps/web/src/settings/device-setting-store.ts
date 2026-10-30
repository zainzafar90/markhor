import type { SettingStorage } from "./device-storage.ts";

export type DeviceStore<T> = {
  get(): T;
  subscribe(listener: () => void): () => void;
  /* after this tab saved, or another tab did */
  refresh(): void;
};

/* per-device value react can subscribe to */
export function createDeviceStore<T>(load: () => T): DeviceStore<T> {
  let held: { value: T } | null = null;
  const listeners = new Set<() => void>();

  function refresh(): void {
    held = { value: load() };
    listeners.forEach((listener) => listener());
  }

  return {
    get() {
      held ??= { value: load() };
      return held.value;
    },
    subscribe(listener) {
      if (listeners.size === 0) {
        window.addEventListener("storage", refresh);
      }

      listeners.add(listener);

      return () => {
        listeners.delete(listener);

        if (listeners.size === 0) {
          window.removeEventListener("storage", refresh);
        }
      };
    },
    refresh,
  };
}

/* unreadable storage reads as absent */
export function readKey(storage: SettingStorage | null, key: string): string | null {
  try {
    return storage?.getItem(key) ?? null;
  } catch {
    return null;
  }
}

/* null value clears the key */
export function writeKey(
  storage: SettingStorage | null,
  key: string,
  value: string | null,
): boolean {
  if (storage === null) {
    return false;
  }

  try {
    if (value === null) {
      storage.removeItem(key);
    } else {
      storage.setItem(key, value);
    }

    return true;
  } catch (error) {
    console.warn("markhor: setting not saved", key, error);

    return false;
  }
}
