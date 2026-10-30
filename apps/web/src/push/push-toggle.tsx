import { useId, type ReactElement } from "react";

import { usePushSetting } from "./use-push-setting.ts";

/* quiet: the ready note shows only when something is wrong */
export function PushToggle(props: { quiet?: boolean }): ReactElement {
  const id = useId();
  const push = usePushSetting();
  const hidden = props.quiet === true && push.routine;

  return (
    <div className="notify-setting">
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={push.on}
          disabled={push.disabled}
          aria-describedby={hidden ? undefined : `${id}-note`}
          onChange={(event) => void push.change(event.target.checked)}
        />
        Phone notifications
      </label>
      {!hidden && (
        <p id={`${id}-note`} className="sidebar-note">
          {push.note}
        </p>
      )}
    </div>
  );
}
