import type { SettingStorage } from "../settings/device-storage.ts";

const ENABLED_KEY = "markhor.notify.runs";

export type NotifyState = "native" | "unsupported" | "needs-https" | "blocked" | "off" | "on";

/* null: this browser has no Notification API */
export type Permission = NotificationPermission | null;

export function browserPermission(): Permission {
  return typeof Notification === "undefined" ? null : Notification.permission;
}

/* browsers deny notifications on http pages */
export function notifyState(
  permission: Permission,
  enabled: boolean,
  secure: boolean,
  native: boolean,
): NotifyState {
  if (native) {
    return "native";
  }

  if (permission === null) {
    return "unsupported";
  }

  if (!secure) {
    return "needs-https";
  }

  if (permission === "denied") {
    return "blocked";
  }

  return enabled && permission === "granted" ? "on" : "off";
}

/* a calm row keeps its note for problems only */
export function showsNote(state: NotifyState, quiet: boolean): boolean {
  return !quiet || (state !== "on" && state !== "off");
}

/* per device; unreadable storage means off */
export function readNotifyEnabled(storage: SettingStorage | null): boolean {
  try {
    return storage?.getItem(ENABLED_KEY) === "1";
  } catch {
    return false;
  }
}

export function saveNotifyEnabled(storage: SettingStorage | null, enabled: boolean): boolean {
  if (storage === null) {
    return false;
  }

  try {
    if (enabled) {
      storage.setItem(ENABLED_KEY, "1");
    } else {
      storage.removeItem(ENABLED_KEY);
    }

    return true;
  } catch {
    return false;
  }
}
