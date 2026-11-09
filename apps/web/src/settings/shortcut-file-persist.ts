import { shortcutFileSettled } from "./shortcuts-file-mirror.ts";
import { SHORTCUTS_KEY, type ShortcutStorage } from "../shortcuts/shortcut-storage.ts";
import type { SaveResult } from "../shortcuts/shortcut-store.ts";

const SAVE_LOCK = "markhor.shortcuts.save";

const FILE_FAILED = "The shortcuts file could not be saved";

let queue: Promise<unknown> = Promise.resolve();

/* one save at a time across windows */
function withSaveLock<T>(work: () => Promise<T>): Promise<T> {
  if (typeof navigator === "undefined" || navigator.locks === undefined) {
    return work();
  }

  return navigator.locks.request(SAVE_LOCK, work);
}

/* saves run one at a time */
export function persisted(
  storage: ShortcutStorage | null,
  write: () => SaveResult,
): Promise<SaveResult> {
  const next = queue.then(() => withSaveLock(() => persistOne(storage, write)));

  queue = next.catch(() => undefined);

  return next;
}

/* failed file write restores old value */
async function persistOne(
  storage: ShortcutStorage | null,
  write: () => SaveResult,
): Promise<SaveResult> {
  const before = storage?.getItem(SHORTCUTS_KEY) ?? null;
  const result = write();

  if (!result.ok || storage === null) {
    return result;
  }

  const written = storage.getItem(SHORTCUTS_KEY);

  if ((await shortcutFileSettled()) === null) {
    return result;
  }

  /* a newer write elsewhere must survive */
  if (storage.getItem(SHORTCUTS_KEY) !== written) {
    return { ok: false, reason: FILE_FAILED };
  }

  if (before === null) {
    storage.removeItem(SHORTCUTS_KEY);
  } else {
    storage.setItem(SHORTCUTS_KEY, before);
  }

  return { ok: false, reason: FILE_FAILED };
}
