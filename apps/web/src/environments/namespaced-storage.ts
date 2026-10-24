import type { StorageLike } from "../send/send-record.ts";

/* keeps each environment's outbox apart in one localStorage */
export function namespacedStorage(storage: StorageLike, namespace: string): StorageLike {
  const prefix = `${namespace}|`;
  const ownKeys = (): string[] => {
    const keys: string[] = [];

    for (let index = 0; index < storage.length; index += 1) {
      const key = storage.key(index);

      if (key?.startsWith(prefix)) {
        keys.push(key.slice(prefix.length));
      }
    }

    return keys;
  };

  return {
    get length() {
      return ownKeys().length;
    },
    key: (index) => ownKeys()[index] ?? null,
    getItem: (key) => storage.getItem(prefix + key),
    setItem: (key, value) => storage.setItem(prefix + key, value),
    removeItem: (key) => storage.removeItem(prefix + key),
  };
}
