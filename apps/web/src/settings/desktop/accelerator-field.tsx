import { useState, type ReactElement } from "react";

import { SettingsTextField } from "../page/settings-text-field.tsx";
import { acceleratorKeys } from "./accelerator-keys.ts";

export function Keycaps(props: { token: string }): ReactElement {
  return (
    <span className="keycaps">
      {acceleratorKeys(props.token).map((key) => (
        <kbd key={key} className="kbd">
          {key}
        </kbd>
      ))}
    </span>
  );
}

/* keycaps at rest, the raw token while editing */
export function AcceleratorField(props: {
  label: string;
  value: string;
  onCommit(value: string): void;
}): ReactElement {
  const [editing, setEditing] = useState(false);

  if (editing) {
    return (
      <SettingsTextField
        label={props.label}
        value={props.value}
        placeholder="None"
        mono
        width={180}
        autoFocus
        onCommit={props.onCommit}
        onDone={() => setEditing(false)}
      />
    );
  }

  return (
    <button
      type="button"
      className="accelerator-button"
      aria-label={`${props.label}: ${props.value === "" ? "none" : props.value}. Edit`}
      onClick={() => setEditing(true)}
    >
      {props.value === "" ? <span>None</span> : <Keycaps token={props.value} />}
    </button>
  );
}
