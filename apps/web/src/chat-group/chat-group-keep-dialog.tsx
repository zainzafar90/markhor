import type { ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { keepConfirmText } from "./chat-group-keep.ts";
import type { ChatGroupKeep } from "./use-chat-group-keep.ts";

export function ChatGroupKeepDialog(props: {
  keep: ChatGroupKeep;
  others: number;
}): ReactElement | null {
  const { state } = props.keep;

  if (state.kind === "idle") {
    return null;
  }

  const busy = state.kind === "pending";

  return (
    <ModalDialog title="Keep this one" onClose={props.keep.cancel}>
      <p className="modal-text">{keepConfirmText(state.label, props.others)}</p>
      {state.kind === "failed" && (
        <p className="form-error" role="alert">
          {state.message}
        </p>
      )}
      <div className="modal-actions">
        <button type="button" className="button" autoFocus onClick={props.keep.cancel}>
          Cancel
        </button>
        <button
          type="button"
          className="button primary"
          disabled={busy}
          onClick={props.keep.confirm}
        >
          {busy ? "Keeping…" : "Keep this one"}
        </button>
      </div>
    </ModalDialog>
  );
}
