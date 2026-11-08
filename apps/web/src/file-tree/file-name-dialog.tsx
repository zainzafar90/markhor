import { useId, useState, type FormEvent, type ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { nameProblem } from "./file-name-rules.ts";

export type NameDialogProps = {
  title: string;
  label: string;
  initial: string;
  submitLabel: string;
  busyLabel: string;
  /* failure text; null when done */
  submit(name: string): Promise<string | null>;
  onClose(): void;
};

export function FileNameDialog(props: NameDialogProps): ReactElement {
  const id = useId();
  const [value, setValue] = useState(props.initial);
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const name = value.trim();
  const problem = name === "" ? null : nameProblem(name);
  const unchanged = name === props.initial;

  function submit(event: FormEvent): void {
    event.preventDefault();
    setBusy(true);
    setFailure(null);
    void props.submit(name).then((message) => {
      if (message === null) {
        props.onClose();
      } else {
        setBusy(false);
        setFailure(message);
      }
    });
  }

  return (
    <ModalDialog title={props.title} onClose={props.onClose}>
      <form className="project-form" onSubmit={submit}>
        <div className="form-field">
          <label htmlFor={id}>{props.label}</label>
          <input
            id={id}
            className="mono"
            value={value}
            autoFocus
            spellCheck={false}
            autoComplete="off"
            autoCapitalize="none"
            onFocus={(event) => event.currentTarget.select()}
            onChange={(event) => setValue(event.target.value)}
          />
          {problem && <p className="form-error">{problem}</p>}
        </div>
        {failure && (
          <p className="form-error" role="alert">
            {failure}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" className="button quiet" onClick={props.onClose}>
            Cancel
          </button>
          <button
            type="submit"
            className="button primary"
            disabled={busy || unchanged || name === "" || problem !== null}
          >
            {busy ? props.busyLabel : props.submitLabel}
          </button>
        </div>
      </form>
    </ModalDialog>
  );
}
