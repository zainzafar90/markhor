import { useId, useState, type KeyboardEvent, type ReactElement } from "react";

import { modelIdProblem } from "./model-choices.ts";

/* inside the composer form: Enter must not send */
export function ModelCustomInput(props: {
  initial: string;
  onSave(model: string): void;
  onCancel(): void;
}): ReactElement {
  const inputId = useId();
  const problemId = useId();
  const [text, setText] = useState(props.initial);
  const [problem, setProblem] = useState<string | null>(null);

  function save(): void {
    const found = modelIdProblem(text);

    if (found !== null) {
      setProblem(found);
      return;
    }

    props.onSave(text.trim());
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      save();
    }

    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      props.onCancel();
    }
  }

  return (
    <span className="model-custom">
      <label htmlFor={inputId} className="visually-hidden">
        Custom model id
      </label>
      <input
        id={inputId}
        className="model-custom-input"
        placeholder="model id"
        spellCheck={false}
        autoCapitalize="off"
        autoComplete="off"
        autoFocus
        value={text}
        aria-invalid={problem !== null || undefined}
        aria-describedby={problem === null ? undefined : problemId}
        onChange={(event) => {
          setText(event.target.value);
          setProblem(null);
        }}
        onKeyDown={onKeyDown}
      />
      {problem !== null && (
        <span id={problemId} role="alert" className="model-custom-problem">
          {problem}
        </span>
      )}
      <button type="button" className="model-custom-action" onClick={save}>
        Use
      </button>
      <button type="button" className="model-custom-action" onClick={props.onCancel}>
        Cancel
      </button>
    </span>
  );
}
