import type { StorageLike } from "../send/send-record.ts";

/* a renamed build briefly wrote these; storage names stay zenro.* */
const RENAMED = /^((?:[^|]*\|)?)markhor([.-])/;

function markhorKeys(storage: StorageLike): string[] {
  const keys: string[] = [];

  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);

    if (key !== null && RENAMED.test(key)) {
      keys.push(key);
    }
  }

  return keys;
}

/* copies a markhor key back to zenro when that is missing, then drops it */
export function repairRenamedKeys(storage: StorageLike): void {
  for (const key of markhorKeys(storage)) {
    const original = key.replace(RENAMED, "$1zenro$2");

    try {
      const value = storage.getItem(key);

      if (value === null || storage.getItem(original) !== null) {
        continue;
      }

      storage.setItem(original, value);
      storage.removeItem(key);
    } catch (error) {
      console.warn("markhor: could not restore a setting", key, error);
    }
  }
}
