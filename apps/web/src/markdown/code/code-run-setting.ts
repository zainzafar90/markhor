import { readKey, writeKey } from "../../settings/device-setting-store.ts";
import type { SettingStorage } from "../../settings/device-storage.ts";

const SKIP_CONFIRM_KEY = "markhor.run.skip-confirm";

/* unreadable storage means ask */
export function asksBeforeRun(storage: SettingStorage | null): boolean {
  return readKey(storage, SKIP_CONFIRM_KEY) !== "1";
}

export function saveAsksBeforeRun(storage: SettingStorage | null, ask: boolean): boolean {
  return writeKey(storage, SKIP_CONFIRM_KEY, ask ? null : "1");
}
