import { shellPart } from "../shell/shell-bridge.ts";
import type { SettingStorage } from "./device-storage.ts";

type ShortcutsFile = {
  read(): Promise<string | null>;
  write(text: string | null): Promise<void>;
};

/* null in browsers */
function shortcutsFile(): ShortcutsFile | null {
  if (typeof window === "undefined") {
    return null;
  }

  return shellPart<ShortcutsFile>("shortcutsFile", ["read", "write"]);
}

const SAVE_LOCK = "markhor.shortcuts.save";

/* one file touch at a time across windows */
export function withSaveLock<T>(work: () => Promise<T>): Promise<T> {
  if (typeof navigator === "undefined" || navigator.locks === undefined) {
    return work();
  }

  return navigator.locks.request(SAVE_LOCK, work);
}

/* the file wins over web storage */
export function hydrateShortcutFile(storage: SettingStorage | null, key: string): Promise<void> {
  return withSaveLock(() => hydrate(storage, key));
}

async function hydrate(storage: SettingStorage | null, key: string): Promise<void> {
  const file = shortcutsFile();

  if (file === null || storage === null) {
    return;
  }

  try {
    const text = await file.read();

    if (text !== null) {
      storage.setItem(key, text);
      return;
    }

    const local = storage.getItem(key);

    if (local !== null) {
      await file.write(local);
    }
  } catch (error) {
    console.warn("markhor: shortcuts file unavailable", error);
  }
}

/* resolves to the last write's error, never rejects */
let pending: Promise<unknown> = Promise.resolve(null);

export function shortcutFileSettled(): Promise<unknown> {
  return pending;
}

/* null removes the file */
export function mirrorToFile(text: string | null): void {
  const file = shortcutsFile();

  if (file === null) {
    return;
  }

  pending = file.write(text).then(
    () => null,
    (error: unknown) => {
      console.warn("markhor: shortcuts file not saved", error);
      return error;
    },
  );
}
