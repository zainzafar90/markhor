export type MigrationStorage = Pick<
  Storage,
  "length" | "key" | "getItem" | "setItem" | "removeItem"
>;

export type MigrationResult = { moved: number; failed: number };

/* versioned records and unsent text keep their zenro name */
const KEPT = /^zenro\.(?:[a-z][a-z-]*\.)*v\d|^zenro\.resend-unsent:/;
const OLD_PREFIX = /^zenro(?=[.-])/;

export function markhorKeyFor(key: string): string | null {
  if (!OLD_PREFIX.test(key) || KEPT.test(key)) {
    return null;
  }

  return key.replace(OLD_PREFIX, "markhor");
}

function moveKey(storage: MigrationStorage, oldKey: string, newKey: string): boolean {
  const value = storage.getItem(oldKey);

  if (value === null) {
    return true;
  }

  if (storage.getItem(newKey) === null) {
    storage.setItem(newKey, value);

    if (storage.getItem(newKey) !== value) {
      return false;
    }
  }

  storage.removeItem(oldKey);

  return true;
}

/* copies each old key to its new name, then removes the old one */
export function migrateLegacyKeys(storage: MigrationStorage): MigrationResult {
  const oldKeys: string[] = [];

  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);

    if (key !== null && markhorKeyFor(key) !== null) {
      oldKeys.push(key);
    }
  }

  const result = { moved: 0, failed: 0 };

  for (const oldKey of oldKeys) {
    const newKey = markhorKeyFor(oldKey);

    try {
      if (newKey !== null && moveKey(storage, oldKey, newKey)) {
        result.moved += 1;
        continue;
      }
    } catch (error) {
      console.warn("markhor: could not move an old setting", oldKey, error);
    }

    result.failed += 1;
  }

  return result;
}
