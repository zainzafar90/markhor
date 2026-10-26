export type BudgetMap<V> = {
  get(key: string): V | undefined;
  /* a read that makes the entry the newest */
  touch(key: string): V | undefined;
  /* an entry over the whole budget is not kept */
  set(key: string, value: V, bytes: number): void;
  delete(key: string): void;
  keepOnly(keep: (value: V) => boolean): void;
  usedBytes(): number;
  size(): number;
};

type Slot<V> = { value: V; bytes: number };

/* Map order is age order; the oldest go first */
export function createBudgetMap<V>(
  maxBytes: number,
  onDrop: (key: string, value: V) => void = () => undefined,
): BudgetMap<V> {
  const slots = new Map<string, Slot<V>>();
  let used = 0;

  function drop(key: string, slot: Slot<V>): void {
    slots.delete(key);
    used -= slot.bytes;
    onDrop(key, slot.value);
  }

  function remove(key: string): void {
    const slot = slots.get(key);

    if (slot !== undefined) {
      drop(key, slot);
    }
  }

  return {
    get: (key) => slots.get(key)?.value,
    touch(key) {
      const slot = slots.get(key);

      if (slot === undefined) {
        return undefined;
      }

      slots.delete(key);
      slots.set(key, slot);

      return slot.value;
    },
    set(key, value, bytes) {
      remove(key);

      if (bytes > maxBytes) {
        return;
      }

      slots.set(key, { value, bytes });
      used += bytes;

      for (const [oldest, slot] of slots) {
        if (used <= maxBytes) {
          break;
        }

        drop(oldest, slot);
      }
    },
    delete: remove,
    keepOnly(keep) {
      for (const [key, slot] of slots) {
        if (!keep(slot.value)) {
          drop(key, slot);
        }
      }
    },
    usedBytes: () => used,
    size: () => slots.size,
  };
}
