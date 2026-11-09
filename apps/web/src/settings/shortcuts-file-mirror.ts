import { shellPart } from "../shell/shell-bridge.ts";
import type { SettingStorage } from "./device-storage.ts";

type ShortcutsFile = {
  read(): Promise<string | null>;
  write(text: string | null): Promise<void>;
  hydrate?(local: string | null): Promise<string | null>;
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
  if (!hasWebLocks()) {
    return work();
  }

  return navigator.locks.request(SAVE_LOCK, work);
}

/* the file wins over web storage */
export function hydrateShortcutFile(storage: SettingStorage | null, key: string): Promise<void> {
  if (hasWebLocks()) {
    return withSaveLock(() => hydrate(storage, key));
  }

  return hydrateInShell(storage, key);
}

function hasWebLocks(): boolean {
  return typeof navigator !== "undefined" && navigator.locks !== undefined;
}

/* insecure origins lack Web Locks; the shell serializes */
async function hydrateInShell(storage: SettingStorage | null, key: string): Promise<void> {
  const file = shortcutsFile();

  if (file?.hydrate === undefined || storage === null) {
    return hydrate(storage, key);
  }

  try {
    const local = storage.getItem(key);
    const text = await file.hydrate(local);

    /* a save landed meanwhile; it is newer */
    if (text !== null && storage.getItem(key) === local) {
      storage.setItem(key, text);
    }
  } catch (error) {
    console.warn("markhor: shortcuts file unavailable", error);
  }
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
