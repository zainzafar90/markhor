import { useId, useState, type ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import type { ForceRemove } from "../../contract/git/worktree-edit-contract.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { forceRemoveBody } from "./worktree-typed-confirm.ts";
import { useWorktreeAction } from "./use-worktree-action.ts";
import { keptBecause, lossSummary } from "../worktree-labels.ts";

const remove = (api: MarkhorApi, worktreeId: string) => api.removeWorktree(worktreeId);

const force = (api: MarkhorApi, worktreeId: string, body: ForceRemove) =>
  api.forceRemoveWorktree(worktreeId, body);

function ForceForm(props: {
  session: AppSession;
  worktree: WorktreeStatus;
  onClose(): void;
}): ReactElement {
  const id = useId();
  const { worktree } = props;
  const [typed, setTyped] = useState("");
  const { state, run } = useWorktreeAction(props.session, force, () => props.onClose(), {
    worktreeId: worktree.worktree_id,
    conversationId: worktree.conversation_id,
    projectId: worktree.project_id,
  });
  const body = forceRemoveBody(worktree, typed);
  const unknown = worktree.uncommitted === null || worktree.unpushed === null;

  return (
    <>
      <p className="modal-text">{lossSummary(worktree)}</p>
      {unknown && (
        <p className="form-error" role="status">
          Git couldn't count what's in this folder, so it can't be force removed yet.
        </p>
      )}
      <p className="modal-text">
        Type <code>{worktree.branch}</code> to confirm.
      </p>
      <div className="form-field">
        <label htmlFor={id}>Branch name</label>
        <input
          id={id}
          className="mono"
          value={typed}
          disabled={unknown}
          autoFocus
          spellCheck={false}
          autoComplete="off"
          autoCapitalize="none"
          onChange={(event) => setTyped(event.target.value)}
        />
      </div>
      {state.kind === "failed" && (
        <p className="form-error" role="alert">
          {state.message}
        </p>
      )}
      <div className="modal-actions">
        <button type="button" className="button quiet" onClick={props.onClose}>
          Cancel
        </button>
        <button
          type="button"
          className="button danger"
          disabled={body === null || state.kind === "busy"}
          onClick={() => body && run(worktree.worktree_id, body)}
        >
          {state.kind === "busy" ? "Removing…" : "Force remove"}
        </button>
      </div>
    </>
  );
}

function AskForm(props: {
  session: AppSession;
  worktree: WorktreeStatus;
  onForce(): void;
  onClose(): void;
}): ReactElement {
  const { worktree } = props;
  const { state, run } = useWorktreeAction(
    props.session,
    remove,
    (reply) => {
      if (reply.outcome === "removed") {
        props.onClose();
      }
    },
    {
      worktreeId: worktree.worktree_id,
      conversationId: worktree.conversation_id,
      projectId: worktree.project_id,
    },
  );
  const kept = state.kind === "done" && state.value.outcome === "kept" ? state.value : null;

  return (
    <>
      <p className="modal-text">
        Remove the worktree for <code>{worktree.branch}</code>? It is only removed when its branch
        is merged and nothing is uncommitted or unpushed.
      </p>
      {kept && (
        <p className="modal-text muted" role="status">
          {keptBecause(kept.reasons)}
        </p>
      )}
      {state.kind === "failed" && (
        <p className="form-error" role="alert">
          {state.message}
        </p>
      )}
      <div className="modal-actions">
        {kept && (
          <button type="button" className="button danger" onClick={props.onForce}>
            Force remove…
          </button>
        )}
        <button type="button" className="button quiet" onClick={props.onClose}>
          {kept ? "Close" : "Cancel"}
        </button>
        {!kept && (
          <button
            type="button"
            className="button primary"
            autoFocus
            disabled={state.kind === "busy"}
            onClick={() => run(worktree.worktree_id)}
          >
            {state.kind === "busy" ? "Checking…" : "Remove"}
          </button>
        )}
      </div>
    </>
  );
}

/* remove asks git first; force is typed, and only after a refusal or on request */
export function RemoveWorktreeDialog(props: {
  session: AppSession;
  worktree: WorktreeStatus;
  startForced?: boolean;
  onClose(): void;
}): ReactElement {
  const [forced, setForced] = useState(props.startForced === true);

  return (
    <ModalDialog
      title={forced ? "Force remove worktree" : "Remove worktree"}
      onClose={props.onClose}
    >
      {forced ? (
        <ForceForm session={props.session} worktree={props.worktree} onClose={props.onClose} />
      ) : (
        <AskForm
          session={props.session}
          worktree={props.worktree}
          onForce={() => setForced(true)}
          onClose={props.onClose}
        />
      )}
    </ModalDialog>
  );
}
