import { isDraftKey, markhorKeyFor } from "./legacy-key-names.ts";

export { markhorKeyFor } from "./legacy-key-names.ts";

export type MigrationStorage = Pick<
  Storage,
  "length" | "key" | "getItem" | "setItem" | "removeItem"
>;

export type MigrationResult = { moved: number; failed: number; kept: number };

/* both texts survive: old first, new after, nothing twice */
export function mergeDrafts(oldText: string, newText: string): string {
  if (newText.includes(oldText)) {
    return newText;
  }

  return oldText.includes(newText) ? oldText : `${oldText}\n\n${newText}`;
}

function writeVerified(storage: MigrationStorage, key: string, value: string): boolean {
  storage.setItem(key, value);

  return storage.getItem(key) === value;
}

type Outcome = "moved" | "kept" | "failed";

function moveKey(storage: MigrationStorage, oldKey: string, newKey: string): Outcome {
  const value = storage.getItem(oldKey);

  if (value === null) {
    return "moved";
  }

  const current = storage.getItem(newKey);

  if (current === null) {
    if (!writeVerified(storage, newKey, value)) {
      return "failed";
    }
  } else if (current !== value) {
    if (!isDraftKey(newKey)) {
      return "kept";
    }

    if (!writeVerified(storage, newKey, mergeDrafts(value, current))) {
      return "failed";
    }
  }

  storage.removeItem(oldKey);

  return "moved";
}

function oldKeysIn(storage: MigrationStorage): string[] {
  const keys: string[] = [];

  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);

    if (key !== null && markhorKeyFor(key) !== null) {
      keys.push(key);
    }
  }

  return keys;
}

function outcomeOf(storage: MigrationStorage, oldKey: string): Outcome {
  const newKey = markhorKeyFor(oldKey);

  try {
    return newKey === null ? "failed" : moveKey(storage, oldKey, newKey);
  } catch (error) {
    console.warn("markhor: could not move an old setting", oldKey, error);

    return "failed";
  }
}

/* copies each old key to its new name; an old value that differs stays */
export function migrateLegacyKeys(storage: MigrationStorage): MigrationResult {
  const result = { moved: 0, failed: 0, kept: 0 };

  for (const oldKey of oldKeysIn(storage)) {
    result[outcomeOf(storage, oldKey)] += 1;
  }

  return result;
}
