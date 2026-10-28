import { useId, useState, type FormEvent, type ReactElement } from "react";

import { cleanServerName } from "../environments/pairing-edit.ts";

/* an empty name goes back to the address label */
export function ServerRenameForm(props: {
  initial: string;
  onSave(name: string | null): void;
  onCancel(): void;
}): ReactElement {
  const id = useId();
  const [text, setText] = useState(props.initial);
  const [problem, setProblem] = useState<string | null>(null);

  function submit(event: FormEvent): void {
    event.preventDefault();

    const checked = cleanServerName(text);

    if (checked.kind === "invalid") {
      setProblem(checked.reason);
      return;
    }

    props.onSave(checked.name);
  }

  return (
    <form className="server-rename" onSubmit={submit}>
      <label htmlFor={id}>Name on this device</label>
      <input
        id={id}
        autoFocus
        autoComplete="off"
        spellCheck={false}
        value={text}
        aria-invalid={problem !== null}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            props.onCancel();
          }
        }}
      />
      <p className="sidebar-hint">Only this device sees this name. The server keeps its own.</p>
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
      <div className="server-rename-actions">
        <button type="submit" className="button small">
          Save
        </button>
        <button type="button" className="button small quiet" onClick={props.onCancel}>
          Cancel
        </button>
      </div>
    </form>
  );
}
