import { useAppSession } from "../app/app-context.tsx";
import type { MergeMethod } from "../contract/git/git-action-contract.ts";
import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { useNow } from "../conversations/use-now.ts";
import { useCommitDraft, type CommitDraft } from "./commit-draft.ts";
import { progressLabel } from "./git-progress.ts";
import { mergeRequest, type ConfirmWay, type ShipRequest } from "./ship-request.ts";
import type { ShipActionId } from "./ship-actions.ts";
import { isSyncAction, syncRequest, type SyncActionId } from "./sync/sync-actions.ts";
import { useGitAction, type ActionState } from "./use-git-action.ts";
import { useGitProgress } from "./use-git-progress.ts";
import type { GitBar } from "./use-git-status.ts";

export type Ship = {
  status: GitStatusReply | null;
  busy: boolean;
  draft: CommitDraft | null;
  setDraft(draft: CommitDraft | null): void;
  state: ActionState;
  progress: string | null;
  run(request: ShipRequest): void;
  press(id: ShipActionId | SyncActionId): void;
  merge(method: MergeMethod): void;
  answer(way: ConfirmWay): void;
  reset(): void;
};

export function useShip(props: { conversationId: string; envLabel: string; bar: GitBar }): Ship {
  const session = useAppSession();
  const { status } = props.bar;
  const [draft, setDraft] = useCommitDraft(session.environment.key, props.conversationId);
  const { state, run, answer, reset } = useGitAction(session, props.conversationId, {
    envLabel: props.envLabel,
    baseBranch: status?.base_branch,
  });
  const note = useGitProgress(props.conversationId);
  const progress = progressLabel(note, useNow(15_000));

  function merge(method: MergeMethod): void {
    const request = status?.pr && mergeRequest(status.pr, method);

    if (request) {
      run(request);
    }
  }

  function press(id: ShipActionId | SyncActionId): void {
    if (isSyncAction(id)) {
      run(syncRequest(id));
    } else if (id === "commit") {
      setDraft(draft ?? { edited: null, unticked: [] });
    } else if (id === "publish") {
      run({ action: "publish", body: { message: null, confirmed: false } });
    } else if (id === "pr") {
      run({ action: "pr", body: { title: null, body: null } });
    } else if (id === "push") {
      run({ action: "push", body: { confirmed: false, branch_off: false } });
    }
  }

  return {
    status,
    busy: state.kind === "running" || progress !== null,
    draft,
    setDraft,
    state,
    progress,
    run,
    press,
    merge,
    answer,
    reset,
  };
}
