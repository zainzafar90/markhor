import { useId, useState, type ReactElement } from "react";

import { deviceStorage } from "../settings/device-storage.ts";
import {
  browserPermission,
  notifyState,
  readNotifyEnabled,
  saveNotifyEnabled,
  type NotifyState,
  type Permission,
} from "./notify-setting.ts";

const NOTE: Record<NotifyState, string> = {
  on: "When a run finishes, fails or needs you while its chat is out of view.",
  off: "When a run finishes, fails or needs you while its chat is out of view.",
  "needs-https":
    "Needs a secure address. Open Markhor over Tailscale HTTPS (rerun the installer with --tailscale-https).",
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

export function NotifyToggle(): ReactElement {
  const id = useId();
  const [enabled, setEnabled] = useState(() => readNotifyEnabled(deviceStorage()));
  const [permission, setPermission] = useState(browserPermission);
  const state = notifyState(permission, enabled, window.isSecureContext);

  async function change(on: boolean): Promise<void> {
    const granted = on ? await permissionFor(permission) : permission;
    const next = on && granted === "granted";

    setPermission(granted);

    if (!saveNotifyEnabled(deviceStorage(), next)) {
      console.warn("markhor: notification setting not saved");
    }

    setEnabled(next);
  }

  return (
    <div className="notify-setting">
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={state === "on"}
          disabled={state !== "on" && state !== "off"}
          aria-describedby={`${id}-note`}
          onChange={(event) => void change(event.target.checked)}
        />
        Desktop notifications
      </label>
      <p id={`${id}-note`} className="sidebar-note">
        {NOTE[state]}
      </p>
    </div>
  );
}
