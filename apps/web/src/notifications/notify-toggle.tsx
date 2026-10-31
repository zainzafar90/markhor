import { useId, type ReactElement } from "react";

import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { showsNote } from "./notify-setting.ts";
import { NOTIFY_NOTE, useNotifySetting } from "./use-notify-setting.ts";

/* quiet: skip the native note when a lead already says it */
export function NotifyToggle(props: { quiet?: boolean }): ReactElement | null {
  const id = useId();
  const { state, change } = useNotifySetting();
  const noted = showsNote(state, props.quiet === true);

  if (state === "native") {
    return props.quiet === true ? null : (
      <div className="notify-setting">
        <p className="sidebar-note">{NOTIFY_NOTE.native}</p>
      </div>
    );
  }

  return (
    <div className="notify-setting">
      <div className="notify-row">
        <span>Desktop notifications</span>
        <SettingsSwitch
          label="Desktop notifications"
          checked={state === "on"}
          disabled={state !== "on" && state !== "off"}
          onChange={(next) => void change(next)}
        />
      </div>
      {noted && (
        <p id={`${id}-note`} className="sidebar-note">
          {NOTIFY_NOTE[state]}
        </p>
      )}
    </div>
  );
}
