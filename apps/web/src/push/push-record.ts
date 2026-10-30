import type { SettingStorage } from "../settings/device-storage.ts";

const RECORD_KEY = "markhor.push.subscription";
const CONSENT_KEY = "markhor.push.consent";
const UNCERTAIN_KEY = "markhor.push.uncertain";
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

/* absent IDs do not prove delivery stopped */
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

export function readPushConsent(storage: SettingStorage | null): boolean {
  try {
    const consent = storage?.getItem(CONSENT_KEY);

    return consent === "on" || (consent == null && readPushRecord(storage) !== null);
  } catch {
    return false;
  }
}

export function savePushConsent(storage: SettingStorage | null, on: boolean): boolean {
  try {
    storage?.setItem(CONSENT_KEY, on ? "on" : "off");

    return storage !== null;
  } catch {
    return false;
  }
}

export function readPushState(storage: SettingStorage | null): "on" | "off" | "unknown" {
  try {
    if (storage?.getItem(UNCERTAIN_KEY) === "yes") {
      return "unknown";
    }

    if (!readPushConsent(storage)) {
      return "off";
    }

    return readPushRecord(storage) === null ? "unknown" : "on";
  } catch {
    return "unknown";
  }
}

export function savePushUncertain(storage: SettingStorage | null, uncertain: boolean): boolean {
  try {
    storage?.setItem(UNCERTAIN_KEY, uncertain ? "yes" : "no");

    return storage !== null;
  } catch {
    return false;
  }
}
