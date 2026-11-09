import { shortcutFileSettled } from "./shortcuts-file-mirror.ts";
import { SHORTCUTS_KEY, type ShortcutStorage } from "../shortcuts/shortcut-storage.ts";
import type { SaveResult } from "../shortcuts/shortcut-store.ts";

const FILE_FAILED = "The shortcuts file could not be saved";

/* failed file write restores old value */
export async function persisted(
  storage: ShortcutStorage | null,
  write: () => SaveResult,
): Promise<SaveResult> {
  const before = storage?.getItem(SHORTCUTS_KEY) ?? null;
  const result = write();

  if (!result.ok || storage === null || (await shortcutFileSettled()) === null) {
    return result;
  }

  if (before === null) {
    storage.removeItem(SHORTCUTS_KEY);
  } else {
    storage.setItem(SHORTCUTS_KEY, before);
  }

  return { ok: false, reason: FILE_FAILED };
}
