import { useId, type ReactElement } from "react";

import { singleDollarFlag, useFlag } from "./rich-flag-store.ts";

export function MathToggle(): ReactElement {
  const id = useId();
  const on = useFlag(singleDollarFlag);

  return (
    <div className="notify-setting">
      <label htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={on}
          aria-describedby={`${id}-note`}
          onChange={(event) => {
            if (!singleDollarFlag.set(event.target.checked)) {
              console.warn("markhor: math setting not saved");
            }
          }}
        />
        Math between single dollar signs
      </label>
      <p id={`${id}-note`} className="sidebar-note">
        Off by default, so "$5 to $10" stays text. Double dollars and \( \) always work.
      </p>
    </div>
  );
}
