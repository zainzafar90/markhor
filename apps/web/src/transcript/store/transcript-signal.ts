/* listeners with no payload */
export function createSignal(): {
  subscribe(listener: () => void): () => void;
  emit(): void;
  clear(): void;
  size(): number;
} {
  const listeners = new Set<() => void>();

  return {
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
    emit: () => listeners.forEach((listener) => listener()),
    clear: () => listeners.clear(),
    size: () => listeners.size,
  };
}
