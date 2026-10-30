import { useState } from "react";

import { deviceStorage } from "../settings/device-storage.ts";
import { currentNativeNoticeLine, hasNativeNotices } from "./notify-native.ts";
import {
  browserPermission,
  notifyState,
  readNotifyEnabled,
  saveNotifyEnabled,
  type NotifyState,
  type Permission,
} from "./notify-setting.ts";

export const NOTIFY_NOTE: Record<NotifyState, string> = {
  native: currentNativeNoticeLine(),
  on: "When a run finishes, fails or needs you while its chat is out of view.",
  off: "When a run finishes, fails or needs you while its chat is out of view.",
  "needs-https": "Notifications need a secure HTTPS address.",
  blocked: "Blocked in this browser's site settings.",
  unsupported: "This browser can't show notifications.",
};

/* asks for permission on first switch-on only */
async function permissionFor(current: Permission): Promise<Permission> {
  if (current !== "default" || typeof Notification === "undefined") {
    return current;
  }

  try {
    return await Notification.requestPermission();
  } catch (error) {
    console.warn("markhor: notification permission request failed", error);
    return current;
  }
}

export type NotifySetting = {
  state: NotifyState;
  change(on: boolean): Promise<void>;
};

export function useNotifySetting(): NotifySetting {
  const [enabled, setEnabled] = useState(() => readNotifyEnabled(deviceStorage()));
  const [permission, setPermission] = useState(browserPermission);
  const state = notifyState(permission, enabled, window.isSecureContext, hasNativeNotices());

  async function change(on: boolean): Promise<void> {
    const granted = on ? await permissionFor(permission) : permission;
    const next = on && granted === "granted";

    setPermission(granted);

    if (!saveNotifyEnabled(deviceStorage(), next)) {
      console.warn("markhor: notification setting not saved");
    }

    setEnabled(next);
  }

  return { state, change };
}
