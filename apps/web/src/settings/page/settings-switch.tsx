import type { ReactElement } from "react";

import "./settings-controls.css";

/* the app's own switch; a button, so no OS-blue box */
export function SettingsSwitch(props: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange(next: boolean): void;
}): ReactElement {
  return (
    <button
      type="button"
      role="switch"
      className="settings-switch"
      aria-label={props.label}
      aria-checked={props.checked}
      disabled={props.disabled}
      onClick={() => props.onChange(!props.checked)}
    >
      <span className="settings-switch-thumb" />
    </button>
  );
}
