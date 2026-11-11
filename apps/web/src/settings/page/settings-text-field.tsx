import { useState, type ReactElement } from "react";

import "./settings-controls.css";

/* saves on blur or Enter, only if changed */
export function SettingsTextField(props: {
  label: string;
  value: string;
  placeholder?: string;
  mono?: boolean;
  width?: number;
  numeric?: boolean;
  disabled?: boolean;
  autoFocus?: boolean;
  onDone?(): void;
  onCommit(value: string): void;
}): ReactElement {
  const { value, onCommit } = props;
  const [text, setText] = useState(value);
  const [seen, setSeen] = useState(value);

  /* saved changes resync the field */
  if (seen !== value) {
    setSeen(value);
    setText(value);
  }

  function commit(): void {
    if (text !== value) {
      onCommit(text);
    }
  }

  return (
    <input
      className="settings-input"
      data-mono={props.mono ? "true" : undefined}
      style={props.width === undefined ? undefined : { width: props.width }}
      aria-label={props.label}
      inputMode={props.numeric ? "numeric" : undefined}
      value={text}
      placeholder={props.placeholder}
      disabled={props.disabled}
      autoFocus={props.autoFocus}
      spellCheck={false}
      autoComplete="off"
      autoCapitalize="none"
      onChange={(event) => setText(event.target.value)}
      onBlur={() => {
        commit();
        props.onDone?.();
      }}
      onKeyDown={(event) => {
        if (event.key === "Enter") {
          commit();
          props.onDone?.();
        }
      }}
    />
  );
}
