import { useId, type ReactElement } from "react";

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
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={state === "on"}
          disabled={state !== "on" && state !== "off"}
          aria-describedby={noted ? `${id}-note` : undefined}
          onChange={(event) => void change(event.target.checked)}
        />
        Desktop notifications
      </label>
      {noted && (
        <p id={`${id}-note`} className="sidebar-note">
          {NOTIFY_NOTE[state]}
        </p>
      )}
    </div>
  );
}
