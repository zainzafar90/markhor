import { useId, useState, type ReactElement } from "react";

import { deviceStorage } from "../settings/device-storage.ts";
import { currentNativeNoticeLine, hasNativeNotices } from "./notify-native.ts";
import {
  browserPermission,
  notifyState,
  readNotifyEnabled,
  saveNotifyEnabled,
  showsNote,
  type NotifyState,
  type Permission,
} from "./notify-setting.ts";

const NOTE: Record<NotifyState, string> = {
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

/* quiet: skip the native note when a lead already says it */
export function NotifyToggle(props: { quiet?: boolean }): ReactElement | null {
  const id = useId();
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

  if (state === "native") {
    return props.quiet === true ? null : (
      <div className="notify-setting">
        <p className="sidebar-note">{NOTE.native}</p>
      </div>
    );
  }

  return (
    <div className="notify-setting">
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={state === "on"}
          disabled={state !== "on" && state !== "off"}
          aria-describedby={showsNote(state, props.quiet === true) ? `${id}-note` : undefined}
          onChange={(event) => void change(event.target.checked)}
        />
        Desktop notifications
      </label>
      {showsNote(state, props.quiet === true) && (
        <p id={`${id}-note`} className="sidebar-note">
          {NOTE[state]}
        </p>
      )}
    </div>
  );
}
