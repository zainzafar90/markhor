import { useState, type ReactElement } from "react";

/* commits on blur or Enter; bad text snaps back */
export function FontSizeField(props: {
  label: string;
  value: number;
  min: number;
  max: number;
  onCommit(size: number): void;
}): ReactElement {
  const { value } = props;
  const [text, setText] = useState(String(value));
  const [seen, setSeen] = useState(value);

  if (seen !== value) {
    setSeen(value);
    setText(String(value));
  }

  function commit(): void {
    const next = Number(text);

    if (text.trim() !== "" && Number.isFinite(next) && next > 0) {
      props.onCommit(next);
    }

    setText(String(value));
  }

  return (
    <input
      className="settings-input"
      style={{ width: 64 }}
      type="number"
      step={0.5}
      min={props.min}
      max={props.max}
      aria-label={props.label}
      value={text}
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
