import { useState, type ReactElement } from "react";

import "./settings-controls.css";

/* saves on blur or Enter, only when the text changed */
export function SettingsTextField(props: {
  label: string;
  value: string;
  placeholder?: string;
  mono?: boolean;
  wide?: boolean;
  width?: number;
  numeric?: boolean;
  disabled?: boolean;
  onCommit(value: string): void;
}): ReactElement {
  const { value, onCommit } = props;
  const [text, setText] = useState(value);
  const [seen, setSeen] = useState(value);

  /* a saved change puts the field back in step */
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
      data-wide={props.wide ? "true" : undefined}
      data-mono={props.mono ? "true" : undefined}
      style={props.width === undefined ? undefined : { width: props.width }}
      aria-label={props.label}
      inputMode={props.numeric ? "numeric" : undefined}
      value={text}
      placeholder={props.placeholder}
      disabled={props.disabled}
      spellCheck={false}
      autoComplete="off"
      autoCapitalize="none"
      onChange={(event) => setText(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") {
          commit();
        }
      }}
    />
  );
}
