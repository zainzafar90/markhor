import type { Listener } from "./transcript-block-index.ts";

/* the set leaves the map once empty */
export function subscribeKeyed(
  map: Map<string, Set<Listener>>,
  key: string,
  listener: Listener,
): () => void {
  const listeners = map.get(key) ?? new Set<Listener>();

  listeners.add(listener);
  map.set(key, listeners);

  return () => {
    listeners.delete(listener);

    if (listeners.size === 0) {
      map.delete(key);
    }
  };
}
