import { useId, type ReactElement } from "react";

import { deviceStorage } from "../markdown/code-run-setting.ts";
import { saveTimelineShown, useTimelineShown } from "./timeline-setting.ts";

export function TimelineToggle(): ReactElement {
  const id = useId();
  const shown = useTimelineShown();

  return (
    <div className="notify-setting">
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={shown}
          aria-describedby={`${id}-note`}
          onChange={(event) => {
            if (!saveTimelineShown(deviceStorage(), event.target.checked)) {
              console.warn("zenro: timeline setting not saved");
            }
          }}
        />
        Chat timeline strip
      </label>
      <p id={`${id}-note`} className="sidebar-note">
        Marks each prompt beside wide chats; click one to jump there.
      </p>
    </div>
  );
}
