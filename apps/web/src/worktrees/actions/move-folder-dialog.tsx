import type { ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { useWorktreeAction } from "./use-worktree-action.ts";
import "../worktree-fields.css";

export type MoveDirection = "local" | "worktree";

const COPY: Record<MoveDirection, { title: string; verb: string; what: string[] }> = {
  local: {
    title: "Move to local checkout",
    verb: "Move to local",
    what: [
      "Your uncommitted changes and new files are applied to the project checkout, and this chat works there from now on.",
      "The worktree folder is then removed. A recovery ref keeps its commits.",
      "Refused if the checkout already has edits to the same files, a run is active, or the worktree has ignored files.",
    ],
  },
  worktree: {
    title: "Move to a new worktree",
    verb: "Move to worktree",
    what: [
      "A new worktree is made from the current commit and your uncommitted changes are carried into it. This chat works there from now on.",
      "The checkout is left without those changes.",
      "Refused while a run is active, or if another open chat uses this checkout and it has edits.",
    ],
  },
};

const call = (direction: MoveDirection) => (api: MarkhorApi, conversationId: string) =>
  direction === "local" ? api.moveToLocal(conversationId) : api.moveToWorktree(conversationId);

const MOVE_CALLS = { local: call("local"), worktree: call("worktree") };

/* refusals are the server's words, unedited */
export function MoveFolderDialog(props: {
  session: AppSession;
  conversationId: string;
  direction: MoveDirection;
  onClose(): void;
}): ReactElement {
  const copy = COPY[props.direction];
  const { state, run } = useWorktreeAction(
    props.session,
    MOVE_CALLS[props.direction],
    () => props.onClose(),
    { conversationId: props.conversationId },
  );
  const busy = state.kind === "busy";

  return (
    <ModalDialog title={copy.title} onClose={props.onClose}>
      {copy.what.map((line) => (
        <p key={line} className="modal-text">
          {line}
        </p>
      ))}
      {state.kind === "failed" && (
        <p className="form-error move-refusal" role="alert">
          {state.message}
        </p>
      )}
      <div className="modal-actions">
        <button type="button" className="button quiet" onClick={props.onClose}>
          Cancel
        </button>
        <button
          type="button"
          className="button primary"
          autoFocus
          disabled={busy}
          onClick={() => run(props.conversationId)}
        >
          {busy ? "Moving…" : copy.verb}
        </button>
      </div>
    </ModalDialog>
  );
}
