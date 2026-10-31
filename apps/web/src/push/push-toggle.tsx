import { useId, type ReactElement } from "react";

import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { usePushSetting } from "./use-push-setting.ts";

/* quiet: the ready note shows only when something is wrong */
export function PushToggle(props: { quiet?: boolean }): ReactElement {
  const id = useId();
  const push = usePushSetting();
  const hidden = props.quiet === true && push.routine;

  return (
    <div className="notify-setting">
      <div className="notify-row">
        <span>Phone notifications</span>
        <SettingsSwitch
          label="Phone notifications"
          describedBy={hidden ? undefined : `${id}-note`}
          checked={push.on}
          disabled={push.disabled}
          onChange={(next) => void push.change(next)}
        />
      </div>
      {!hidden && (
        <p id={`${id}-note`} className="sidebar-note">
          {push.note}
        </p>
      )}
    </div>
  );
}
