import type { SettingStorage } from "../markdown/code-run-setting.ts";

const ENABLED_KEY = "zenro.notify.runs";

export type NotifyState = "unsupported" | "blocked" | "off" | "on";

/* null: this browser has no Notification API */
export type Permission = NotificationPermission | null;

export function browserPermission(): Permission {
  return typeof Notification === "undefined" ? null : Notification.permission;
}

export function notifyState(permission: Permission, enabled: boolean): NotifyState {
  if (permission === null) {
    return "unsupported";
  }

  if (permission === "denied") {
    return "blocked";
  }

  return enabled && permission === "granted" ? "on" : "off";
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
