import type { ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import type { CommandState } from "./use-schedule-command.ts";

export function ScheduleDeleteDialog(props: {
  name: string;
  state: CommandState;
  onConfirm(): void;
  onClose(): void;
}): ReactElement {
  const busy = props.state.kind === "pending";

  return (
    <ModalDialog title="Delete scheduled task" onClose={props.onClose}>
      <p className="modal-text">
        Delete “{props.name}”? It stops running. Chats from its past runs stay.
      </p>
      {props.state.kind === "failed" && (
        <p className="form-error" role="alert">
          {props.state.message}
        </p>
      )}
      <div className="modal-actions">
        <button type="button" className="button" autoFocus onClick={props.onClose}>
          Keep it
        </button>
        <button type="button" className="button danger" disabled={busy} onClick={props.onConfirm}>
          {busy ? "Deleting…" : "Delete"}
        </button>
      </div>
    </ModalDialog>
  );
}
