import type { StorageLike } from "../send/send-record.ts";

export type SettingStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

/* null when storage is blocked; the whole surface, for stores that list keys */
export function deviceStorageLike(): StorageLike | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/* null when storage is blocked */
export function deviceStorage(): SettingStorage | null {
  return deviceStorageLike();
}
