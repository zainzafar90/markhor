export type SettingStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

const SKIP_CONFIRM_KEY = "zenro.run.skip-confirm";

export function deviceStorage(): SettingStorage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/* unreadable storage means ask */
export function asksBeforeRun(storage: SettingStorage | null): boolean {
  try {
    return storage?.getItem(SKIP_CONFIRM_KEY) !== "1";
  } catch {
    return true;
  }
}

export function saveAsksBeforeRun(storage: SettingStorage | null, ask: boolean): boolean {
  if (storage === null) {
    return false;
  }

  try {
    if (ask) {
      storage.removeItem(SKIP_CONFIRM_KEY);
    } else {
      storage.setItem(SKIP_CONFIRM_KEY, "1");
    }

    return true;
  } catch {
    return false;
  }
}
