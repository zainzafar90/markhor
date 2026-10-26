export const SHORTCUTS_KEY = "zenro.shortcuts";

export const UNREADABLE = "Saved shortcuts could not be read";

export const NOT_SAVED = "This browser would not save the shortcut";

export type ShortcutStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

/* only changed actions; null is unassigned */
export type Saved = Record<string, string | null>;

export type Read = { kind: "saved"; saved: Saved } | { kind: "bad"; reason: string };

export type Written = { ok: true } | { ok: false; reason: string };

function isSaved(value: unknown): value is Saved {
  return (
    typeof value === "object" &&
    value !== null &&
    !Array.isArray(value) &&
    Object.values(value).every((each) => each === null || typeof each === "string")
  );
}

export function readSaved(storage: ShortcutStorage | null): Read {
  try {
    const raw = storage?.getItem(SHORTCUTS_KEY) ?? null;

    if (raw === null) {
      return { kind: "saved", saved: {} };
    }

    const parsed: unknown = JSON.parse(raw);

    return isSaved(parsed) ? { kind: "saved", saved: parsed } : { kind: "bad", reason: UNREADABLE };
  } catch (error) {
    console.warn("zenro: shortcuts unreadable", error);
    return { kind: "bad", reason: UNREADABLE };
  }
}

/* an empty set removes the key */
export function writeSaved(storage: ShortcutStorage, saved: Saved, failure: string): Written {
  try {
    if (Object.keys(saved).length === 0) {
      storage.removeItem(SHORTCUTS_KEY);
    } else {
      storage.setItem(SHORTCUTS_KEY, JSON.stringify(saved));
    }
  } catch (error) {
    console.warn(failure, error);
    return { ok: false, reason: NOT_SAVED };
  }

  return { ok: true };
}
