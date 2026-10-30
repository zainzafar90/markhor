import { useId, type ReactElement } from "react";

import { usePushSetting } from "./use-push-setting.ts";

export function PushToggle(): ReactElement {
  const id = useId();
  const push = usePushSetting();

  return (
    <div className="notify-setting">
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={push.on}
          disabled={push.disabled}
          aria-describedby={`${id}-note`}
          onChange={(event) => void push.change(event.target.checked)}
        />
        Phone notifications
      </label>
      <p id={`${id}-note`} className="sidebar-note">
        {push.note}
      </p>
    </div>
  );
}
