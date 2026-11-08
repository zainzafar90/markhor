import { useState, type FormEvent, type ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import type { CreationRequest } from "../../conversations/use-conversation-creator.ts";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { BasePicker } from "./base-picker.tsx";
import { initialBase } from "./base-picker-model.ts";
import { BranchNameField } from "./branch-name-field.tsx";
import { typedBranch } from "./branch-name.ts";
import { PreviousWorktrees } from "./worktree-previous-list.tsx";
import { useNewWorktreeData } from "./use-new-worktree-data.ts";

type Props = {
  envKey: string;
  projectId: string;
  projectName: string;
  onStart(request: CreationRequest): void;
  onClose(): void;
};

function NewWorktreeForm(props: Props & { session: AppSession }): ReactElement {
  const { bases, rows, prefix, reuseFailed } = useNewWorktreeData(props.session, props.projectId);
  const [picked, setPicked] = useState<string | null>(null);
  const [typed, setTyped] = useState<string | null>(null);
  const [reuse, setReuse] = useState<string | null>(null);
  const list = bases.data;
  const base = picked ?? (list === undefined ? null : initialBase(list));
  const branch = typed ?? prefix;

  function start(event: FormEvent): void {
    event.preventDefault();

    const request = { envKey: props.envKey, harness: null, projectId: props.projectId };
    const name = typedBranch(branch, prefix);

    props.onStart(
      reuse === null
        ? {
            ...request,
            mode: "worktree",
            ...(base === null ? {} : { base }),
            ...(name === null ? {} : { branch: name }),
          }
        : { ...request, mode: "worktree", reuseWorktree: reuse },
    );
  }

  return (
    <form className="project-form" onSubmit={start}>
      {reuse === null && bases.isPending && <p className="form-hint">Reading branches…</p>}
      {reuse === null && list !== undefined && (
        <BasePicker list={list} value={base} onChange={setPicked} />
      )}
      {reuse === null && bases.isError && (
        <p className="form-hint" role="status">
          Branches didn't load ({bases.error.message}). This starts from the checked-out branch.
        </p>
      )}
      {reuse === null && <BranchNameField prefix={prefix} value={branch} onChange={setTyped} />}
      {reuseFailed && (
        <p className="form-hint" role="status">
          Previous worktrees didn't load.
        </p>
      )}
      <PreviousWorktrees rows={rows} value={reuse} onChange={setReuse} />
      <div className="modal-actions">
        <button type="button" className="button quiet" onClick={props.onClose}>
          Cancel
        </button>
        <button
          type="submit"
          className="button primary"
          disabled={bases.isPending && reuse === null}
        >
          {reuse === null ? "Start worktree chat" : "Continue in worktree"}
        </button>
      </div>
    </form>
  );
}

export function NewWorktreeDialog(props: Props): ReactElement {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.envKey);

  return (
    <ModalDialog title={`New worktree chat · ${props.projectName}`} onClose={props.onClose}>
      {session ? (
        <NewWorktreeForm {...props} session={session} />
      ) : (
        <p className="modal-text">That server is no longer paired.</p>
      )}
    </ModalDialog>
  );
}
