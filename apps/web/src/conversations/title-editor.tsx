import { useId, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

type TitleEditorProps = {
  initial: string;
  label: string;
  className?: string;
  onSave(title: string): Promise<string | null>;
  /* refocus is false when focus already moved away */
  onDone(refocus: boolean): void;
};

/* Enter saves, Escape or leaving cancels */
export function TitleEditor(props: TitleEditorProps): ReactElement {
  const [value, setValue] = useState(props.initial);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const errorId = useId();
  const input = useRef<HTMLInputElement>(null);
  const focused = (): boolean => document.activeElement === input.current;

  async function save(): Promise<void> {
    if (saving) {
      return;
    }

    if (value.trim() === props.initial) {
      props.onDone(true);
      return;
    }

    setSaving(true);

    const problem = await props.onSave(value);

    setSaving(false);

    if (problem === null) {
      props.onDone(focused());
      return;
    }

    setError(problem);
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter") {
      event.preventDefault();
      void save();
    }

    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      props.onDone(true);
    }
  }

  return (
    <span className={`title-editor ${props.className ?? ""}`}>
      <input
        ref={input}
        className="title-input"
        aria-label={props.label}
        aria-invalid={error !== null}
        aria-describedby={error === null ? undefined : errorId}
        value={value}
        readOnly={saving}
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="none"
        spellCheck={false}
        autoFocus
        onFocus={(event) => event.currentTarget.select()}
        onChange={(event) => {
          setValue(event.target.value);
          setError(null);
        }}
        onKeyDown={onKeyDown}
        onBlur={() => {
          if (!saving) {
            props.onDone(false);
          }
        }}
      />
      {error !== null && (
        <span id={errorId} className="title-error" role="alert">
          {error}
        </span>
      )}
    </span>
  );
}
