import { useId, useState, type FormEvent, type ReactElement } from "react";

import type { MarkhorApi } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { branchProblem, sanitizeBranchName } from "../new-chat/branch-name.ts";
import { useWorktreeAction } from "./use-worktree-action.ts";

const rename = (api: MarkhorApi, worktreeId: string, branch: string) =>
  api.renameBranch(worktreeId, branch);

export function RenameBranchDialog(props: {
  session: AppSession;
  worktreeId: string;
  conversationId: string;
  projectId: string;
  branch: string;
  onClose(): void;
}): ReactElement {
  const id = useId();
  const [value, setValue] = useState(props.branch);
  const { state, run } = useWorktreeAction(props.session, rename, () => props.onClose(), {
    worktreeId: props.worktreeId,
    conversationId: props.conversationId,
    projectId: props.projectId,
  });
  const clean = sanitizeBranchName(value);
  const problem = value === clean ? branchProblem(clean) : null;
  const unchanged = clean === props.branch;

  function submit(event: FormEvent): void {
    event.preventDefault();
    run(props.worktreeId, clean);
  }

  return (
    <ModalDialog title="Rename branch" onClose={props.onClose}>
      <form className="project-form" onSubmit={submit}>
        <div className="form-field">
          <label htmlFor={id}>Branch name</label>
          <input
            id={id}
            className="mono"
            value={value}
            autoFocus
            spellCheck={false}
            autoComplete="off"
            autoCapitalize="none"
            onChange={(event) => setValue(event.target.value)}
          />
          <p className="form-hint">
            {value === clean ? "Renaming moves the local branch only." : `Will be ${clean}`}
          </p>
          {problem && <p className="form-error">{problem}</p>}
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
            type="submit"
            className="button primary"
            disabled={state.kind === "busy" || unchanged || clean === "" || problem !== null}
          >
            {state.kind === "busy" ? "Renaming…" : "Rename"}
          </button>
        </div>
      </form>
    </ModalDialog>
  );
}
