import type { ReactElement } from "react";

import { SettingsSwitch } from "../../settings/page/settings-switch.tsx";

/* a label so the text toggles too */
export function MockSwitch(props: {
  label: string;
  checked: boolean;
  onChange(next: boolean): void;
}): ReactElement {
  return (
    <label className="mock-switch">
      <span>{props.label}</span>
      <SettingsSwitch label={props.label} checked={props.checked} onChange={props.onChange} />
    </label>
  );
}
