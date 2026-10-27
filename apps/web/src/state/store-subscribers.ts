export type Subscribers = {
  subscribe(listener: () => void): () => void;
  notify(): void;
  clear(): void;
};

/* the listener half of a useSyncExternalStore source */
export function createSubscribers(): Subscribers {
  const listeners = new Set<() => void>();

  return {
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
    notify() {
      for (const listener of listeners) {
        listener();
      }
    },
    clear() {
      listeners.clear();
    },
  };
}
