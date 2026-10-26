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
