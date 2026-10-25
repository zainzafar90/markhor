import type { SettingStorage } from "../markdown/code-run-setting.ts";

const RECORD_KEY = "zenro.push.subscription";
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

/* this device's server subscription id; null means off */
export function readPushRecord(storage: SettingStorage | null): string | null {
  try {
    const value = storage?.getItem(RECORD_KEY) ?? null;

    return value !== null && UUID.test(value) ? value : null;
  } catch {
    return null;
  }
}

export function savePushRecord(storage: SettingStorage | null, id: string | null): boolean {
  if (storage === null) {
    return false;
  }

  try {
    if (id === null) {
      storage.removeItem(RECORD_KEY);
    } else {
      storage.setItem(RECORD_KEY, id);
    }

    return true;
  } catch {
    return false;
  }
}
