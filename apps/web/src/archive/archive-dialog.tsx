import { useQueryClient } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import { staleKeys } from "../environments/env-invalidation.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { keptBecause } from "../worktrees/worktree-labels.ts";

type ArchiveState =
  | { kind: "idle" }
  | { kind: "archiving" }
  | { kind: "kept"; message: string }
  | { kind: "failed"; message: string };

export function ArchiveDialog(props: {
  envKey: string;
  conversationId: string;
  title: string;
  hasWorktree: boolean;
  onClose(): void;
}): ReactElement {
  const environments = useEnvironments();
  const queryClient = useQueryClient();
  const checkId = useId();
  const [removeWorktree, setRemoveWorktree] = useState(props.hasWorktree);
  const [state, setState] = useState<ArchiveState>({ kind: "idle" });
  const session = sessionFor(environments, props.envKey);

  function archive(): void {
    if (!session) {
      setState({ kind: "failed", message: "That server is no longer paired." });
      return;
    }

    setState({ kind: "archiving" });
    void session.api
      .archiveConversation(props.conversationId, { remove_worktree: removeWorktree })
      .then((result) => {
        if (result.kind !== "ok") {
          setState({
            kind: "failed",
            message: workspaceErrorCopy(result, { envLabel: session.environment.label }),
          });
          return;
        }

        staleKeys(props.envKey, null).forEach(
          (queryKey) => void queryClient.invalidateQueries({ queryKey }),
        );

        const worktree = result.value.worktree;

        if (worktree?.outcome === "kept") {
          setState({ kind: "kept", message: keptBecause(worktree.reasons) });
          return;
        }

        props.onClose();
      });
  }

  if (state.kind === "kept") {
    return (
      <ModalDialog title="Archived" onClose={props.onClose}>
        <p className="modal-text">“{props.title}” is archived. Its worktree stays on disk.</p>
        <p className="modal-text muted" role="status">
          {state.message} You can remove it later from Worktrees.
        </p>
        <div className="modal-actions">
          <button type="button" className="button primary" autoFocus onClick={props.onClose}>
            OK
          </button>
        </div>
      </ModalDialog>
    );
  }

  return (
    <ModalDialog title="Archive chat" onClose={props.onClose}>
      <p className="modal-text">
        “{props.title}” leaves the sidebar. Runs keep going, and you can unarchive it anytime.
      </p>
      {props.hasWorktree && (
        <label className="modal-check" htmlFor={checkId}>
          <input
            id={checkId}
            type="checkbox"
            checked={removeWorktree}
            onChange={(event) => setRemoveWorktree(event.target.checked)}
          />
          <span>
            Also remove its worktree
            <span className="muted">
              {" "}
              — only if it's merged with nothing uncommitted or unpushed
            </span>
          </span>
        </label>
      )}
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
          className="button primary"
          autoFocus
          disabled={state.kind === "archiving"}
          onClick={archive}
        >
          {state.kind === "archiving" ? "Archiving…" : "Archive"}
        </button>
      </div>
    </ModalDialog>
  );
}
