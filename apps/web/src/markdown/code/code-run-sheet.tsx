import { useEffect, useId, useRef, useState, type FormEvent, type ReactElement } from "react";

import { SettingsSwitch } from "../../settings/page/settings-switch.tsx";
import { saveAsksBeforeRun } from "./code-run-setting.ts";
import { deviceStorage } from "../../settings/device-storage.ts";
import type { RunCommand } from "./code-run.ts";

/* native modal: focus trap and Escape */
export function CodeRunSheet(props: {
  code: string;
  run: RunCommand;
  error: string | null;
  onSent(): void;
  onClose(): void;
}): ReactElement {
  const dialog = useRef<HTMLDialogElement | null>(null);
  const send = useRef<HTMLButtonElement | null>(null);
  const titleId = useId();
  const [dontAsk, setDontAsk] = useState(false);
  const [error, setError] = useState(props.error);

  useEffect(() => {
    const element = dialog.current;

    if (element && !element.open) {
      element.showModal();
      send.current?.focus();
    }
  }, []);

  function confirm(event: FormEvent): void {
    event.preventDefault();

    const outcome = props.run(props.code);

    if (outcome.kind === "failed") {
      setError(outcome.message);
      return;
    }

    if (dontAsk && !saveAsksBeforeRun(deviceStorage(), false)) {
      console.warn("markhor: could not save the run confirm setting");
    }

    props.onSent();
  }

  return (
    <dialog
      ref={dialog}
      className="code-run-sheet"
      aria-labelledby={titleId}
      onClose={props.onClose}
    >
      <form className="code-run-form" onSubmit={confirm}>
        <h2 id={titleId} className="code-run-title">
          Run this command?
        </h2>
        <p className="code-run-note">
          This sends it to the agent as a message. It runs under the agent's own permissions.
        </p>
        <pre className="code-run-command">{props.code}</pre>
        <label className="code-run-ask">
          Don't ask again on this device
          <SettingsSwitch
            label="Don't ask again on this device"
            checked={dontAsk}
            onChange={setDontAsk}
          />
        </label>
        {error && (
          <p className="code-run-error" role="alert">
            {error}
          </p>
        )}
        <div className="code-run-actions">
          <button type="button" className="button" onClick={() => dialog.current?.close()}>
            Cancel
          </button>
          <button type="submit" className="button primary" ref={send}>
            Send to agent
          </button>
        </div>
      </form>
    </dialog>
  );
}
