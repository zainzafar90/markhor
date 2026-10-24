import type { ReactElement } from "react";

import { BranchIcon } from "../art/icon.tsx";
import type { WorktreeStatus } from "../contract/worktree-contract.ts";
import { relativeTime } from "../conversations/relative-time.ts";
import { baseName } from "../projects/project-rules.ts";
import type { RemoveState } from "./use-remove-worktree.ts";
import { WORKTREE_STATE_LABEL, worktreeCounts } from "./worktree-labels.ts";

export function projectFolderOf(worktree: Pick<WorktreeStatus, "kind" | "path">): string {
  const marker = worktree.path.indexOf("/.zenro-worktrees/");

  return marker === -1 ? worktree.path : worktree.path.slice(0, marker);
}

function RemoveResult(props: { state: RemoveState | undefined }): ReactElement | null {
  const { state } = props;

  if (state === undefined || state.kind === "removing") {
    return null;
  }

  if (state.kind === "removed") {
    return <p className="worktree-result">Removed. The branch was deleted locally.</p>;
  }

  return (
    <p
      className="worktree-result worktree-result-kept"
      role={state.kind === "failed" ? "alert" : "status"}
    >
      {state.message}
    </p>
  );
}

export function WorktreeItem(props: {
  worktree: WorktreeStatus;
  now: number;
  state: RemoveState | undefined;
  onRemove(): void;
  onOpenChat(): void;
}): ReactElement {
  const { worktree, state } = props;
  const age = relativeTime(worktree.created_at, props.now);

  return (
    <li className="worktree-item">
      <div className="worktree-main">
        <BranchIcon size={15} />
        <span className="worktree-branch">{worktree.branch}</span>
        <span className={`state-pill state-${worktree.state}`}>
          {WORKTREE_STATE_LABEL[worktree.state]}
        </span>
      </div>
      <p className="worktree-meta tabular">
        <span>{baseName(projectFolderOf(worktree))}</span>
        <span>
          {worktree.kind === "branch" ? "PR branch, no folder" : worktreeCounts(worktree)}
        </span>
        {age && <span>made {age}</span>}
        {worktree.size_bytes === null && <span className="muted">size not measured</span>}
      </p>
      <p className="panel-path">{worktree.path}</p>
      <div className="worktree-actions">
        <button type="button" className="button small quiet" onClick={props.onOpenChat}>
          Open chat
        </button>
        {worktree.pr_url && (
          <a className="button small quiet" href={worktree.pr_url} target="_blank" rel="noreferrer">
            PR{worktree.pr_number ? ` #${worktree.pr_number}` : ""} ↗
          </a>
        )}
        <button
          type="button"
          className="button small"
          disabled={state?.kind === "removing" || state?.kind === "removed"}
          onClick={props.onRemove}
        >
          {state?.kind === "removing" ? "Checking…" : "Remove"}
        </button>
      </div>
      <RemoveResult state={state} />
    </li>
  );
}
