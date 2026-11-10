import { useState, type ReactElement } from "react";

import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { customSnoozeUntil, localInputValue } from "./snooze-custom.ts";

const HOUR_MS = 60 * 60 * 1000;

export function SnoozeCustomDialog(props: {
  onPick(until: string): void;
  onClose(): void;
}): ReactElement {
  const [start] = useState(() => Date.now());
  const [value, setValue] = useState(() => localInputValue(start + HOUR_MS));
  const [problem, setProblem] = useState<string | null>(null);

  function submit(): void {
    const until = customSnoozeUntil(value, Date.now());

    if (until === null) {
      setProblem("Pick a date and time that is still ahead.");

      return;
    }

    props.onPick(until);
    props.onClose();
  }

  return (
    <ModalDialog title="Snooze until" onClose={props.onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        <input
          className="settings-input"
          type="datetime-local"
          aria-label="Wake date and time"
          min={localInputValue(start)}
          value={value}
          onChange={(event) => {
            setValue(event.target.value);
            setProblem(null);
          }}
        />
        {problem !== null && (
          <p className="form-error" role="alert">
            {problem}
          </p>
        )}
        <div className="modal-actions">
          <button type="button" className="button" onClick={props.onClose}>
            Cancel
          </button>
          <button type="submit" className="button primary">
            Snooze
          </button>
        </div>
      </form>
    </ModalDialog>
  );
}
