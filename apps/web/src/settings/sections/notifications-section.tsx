import type { ReactElement } from "react";

import { NOTIFY_NOTE, useNotifySetting } from "../../notifications/use-notify-setting.ts";
import { usePushSetting } from "../../push/use-push-setting.ts";
import { SettingsGroup, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSwitch } from "../page/settings-switch.tsx";

function DesktopRow(): ReactElement {
  const { state, change } = useNotifySetting();

  /* the desktop app shows its own; nothing to switch */
  if (state === "native") {
    return <SettingsRow title="Desktop notifications" note={NOTIFY_NOTE.native} />;
  }

  return (
    <SettingsRow title="Desktop notifications" note={NOTIFY_NOTE[state]}>
      <SettingsSwitch
        label="Desktop notifications"
        checked={state === "on"}
        disabled={state !== "on" && state !== "off"}
        onChange={(next) => void change(next)}
      />
    </SettingsRow>
  );
}

function PhoneRow(): ReactElement {
  const push = usePushSetting();

  return (
    <SettingsRow title="Phone notifications" note={push.note}>
      <SettingsSwitch
        label="Phone notifications"
        checked={push.on}
        disabled={push.disabled}
        onChange={(next) => void push.change(next)}
      />
    </SettingsRow>
  );
}

export function NotificationsSection(): ReactElement {
  return (
    <SettingsGroup title="When a run needs you">
      <DesktopRow />
      <PhoneRow />
    </SettingsGroup>
  );
}
