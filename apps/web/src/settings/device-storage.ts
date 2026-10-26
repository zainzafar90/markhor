export type SettingStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

/* null when storage is blocked */
export function deviceStorage(): SettingStorage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}
