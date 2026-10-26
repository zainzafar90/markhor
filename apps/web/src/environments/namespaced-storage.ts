import { keysWithPrefix } from "../send/keys-with-prefix.ts";
import type { StorageLike } from "../send/send-record.ts";

/* keeps each environment's outbox apart in one localStorage */
export function namespacedStorage(storage: StorageLike, namespace: string): StorageLike {
  const prefix = `${namespace}|`;
  const ownKeys = (): string[] =>
    keysWithPrefix(storage, prefix).map((key) => key.slice(prefix.length));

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
