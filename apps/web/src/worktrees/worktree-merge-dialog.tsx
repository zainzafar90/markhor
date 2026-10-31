import { useQuery, useQueryClient } from "@tanstack/react-query";
import type { ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { MergeSplitButton } from "../git/merge-split-button.tsx";
import { mergeRequest } from "../git/ship-request.ts";
import { ShipResult } from "../git/ship-result.tsx";
import { useGitAction } from "../git/use-git-action.ts";
import { gitRefreshQuery, gitStatusQuery, mergeStatus } from "../git/use-git-status.ts";
import { AppSessionContext } from "../app/app-context.tsx";
import { ModalDialog } from "../shell/modal-dialog.tsx";
import { refreshWorktreeAction } from "./actions/worktree-action-refresh.ts";
import { worktreeMergeReason } from "./worktree-merge-model.ts";

function MergeForm(props: { session: AppSession; worktree: WorktreeStatus }): ReactElement {
  const { session, worktree } = props;
  const id = worktree.conversation_id;
  const queryClient = useQueryClient();
  const local = useQuery(gitStatusQuery(session, id));
  const refreshed = useQuery({ ...gitRefreshQuery(session, id), enabled: local.isSuccess });
  const status = local.data ? mergeStatus(local.data, refreshed.data) : null;
  const { state, run, answer, reset } = useGitAction(
    session,
    id,
    { envLabel: session.environment.label, baseBranch: worktree.base_branch },
    () =>
      void refreshWorktreeAction(queryClient, session.environment.key, {
        worktreeId: worktree.worktree_id,
        conversationId: id,
        projectId: worktree.project_id,
      }),
  );
  const error = local.error?.message ?? refreshed.error?.message ?? null;
  const reason = error ?? worktreeMergeReason(worktree, status);

  return (
    <>
      <p className="modal-text">
        Merge PR #{worktree.pr_number} into its base on GitHub. Your worktree must be clean and
        pushed. The server rechecks the PR head and repository merge rules.
      </p>
      <MergeSplitButton
        conversationId={id}
        reason={reason}
        busy={state.kind === "running" || state.kind === "done"}
        onMerge={(method) => {
          const request = status?.pr && mergeRequest(status.pr, method);

          if (request && reason === null) {
            run(request);
          }
        }}
      />
      {reason && (
        <p className="modal-text" role="status">
          {reason}
        </p>
      )}
      {error && (
        <button
          type="button"
          className="button small"
          onClick={() => {
            void local.refetch();
            void refreshed.refetch();
          }}
        >
          Retry
        </button>
      )}
      <ShipResult state={state} progress={null} onAnswer={answer} onDismiss={reset} />
    </>
  );
}

export function WorktreeMergeDialog(props: {
  session: AppSession;
  worktree: WorktreeStatus;
  onClose(): void;
}): ReactElement {
  return (
    <AppSessionContext.Provider value={props.session}>
      <ModalDialog title="Merge into base" onClose={props.onClose}>
        <MergeForm session={props.session} worktree={props.worktree} />
        <div className="modal-actions">
          <button type="button" className="button quiet" onClick={props.onClose}>
            Close
          </button>
        </div>
      </ModalDialog>
    </AppSessionContext.Provider>
  );
}
