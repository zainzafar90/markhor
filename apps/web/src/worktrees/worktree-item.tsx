import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { BranchIcon } from "../art/icon.tsx";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { relativeTime } from "../conversations/relative-time.ts";
import { safeWebHref } from "../markdown/parse/markdown-href.ts";
import { baseName } from "../projects/project-rules.ts";
import { worktreeBadge, type WorktreeBadge } from "./worktree-badge.ts";
import { WorktreeDialogs, useWorktreeDialog } from "./actions/worktree-dialogs.tsx";
import { WORKTREE_STATE_LABEL, worktreeCounts } from "./worktree-labels.ts";
import { WorktreeMergeDialog } from "./worktree-merge-dialog.tsx";
import { WorktreeItemMenu } from "./worktree-item-menu.tsx";
import { sizeLabel } from "./worktree-size.ts";
import { ExternalIcon } from "../art/arrow-icons.tsx";

export function projectFolderOf(worktree: Pick<WorktreeStatus, "kind" | "path">): string {
  const marker = worktree.path.indexOf("/.markhor-worktrees/");

  return marker === -1 ? worktree.path : worktree.path.slice(0, marker);
}

function statusClass(worktree: WorktreeStatus, badge: WorktreeBadge | null): string {
  return badge?.kind === "stale" ? "state-abandoned" : `state-${worktree.state}`;
}

function statusText(worktree: WorktreeStatus, badge: WorktreeBadge | null): string {
  const state = WORKTREE_STATE_LABEL[worktree.state];

  if (badge === null || badge.kind === "merged") {
    return state;
  }

  return `${badge.label} · ${state}`;
}

export function WorktreeItem(props: {
  session: AppSession;
  worktree: WorktreeStatus;
  now: number;
  lastActivity: string | null;
  idleDays: number | null;
  showProject: boolean;
  onOpenChat(): void;
}): ReactElement {
  const { worktree } = props;
  const [dialog, setDialog] = useWorktreeDialog();
  const [merging, setMerging] = useState(false);
  const age = relativeTime(worktree.created_at, props.now);
  const badge = worktreeBadge(worktree, props.lastActivity, props.now, props.idleDays);
  const branchOnly = worktree.kind === "branch";
  const prHref = safeWebHref(worktree.pr_url);

  return (
    <li className="worktree-item">
      <div className="worktree-main">
        <BranchIcon size={15} />
        <span className="worktree-branch">{worktree.branch}</span>
        <span className={`state-pill worktree-status ${statusClass(worktree, badge)}`}>
          {statusText(worktree, badge)}
        </span>
        <div className="worktree-actions">
          <button type="button" className="button small" onClick={props.onOpenChat}>
            Open chat
          </button>
          <span className="worktree-actions-hover">
            {prHref !== null && (
              <a className="button small quiet" href={prHref} target="_blank" rel="noreferrer">
                PR{worktree.pr_number ? ` #${worktree.pr_number}` : ""} <ExternalIcon />
              </a>
            )}
            <button
              type="button"
              className="button small quiet"
              onClick={() => setDialog({ kind: "remove" })}
            >
              Remove
            </button>
            <WorktreeItemMenu
              worktree={worktree}
              onDialog={setDialog}
              onMerge={() => setMerging(true)}
            />
          </span>
        </div>
      </div>
      <p className="panel-path">{worktree.path}</p>
      <p className="worktree-meta tabular">
        {props.showProject && <span>{baseName(projectFolderOf(worktree))}</span>}
        <span>{branchOnly ? "PR branch, no folder" : worktreeCounts(worktree)}</span>
        {!branchOnly && <span>{sizeLabel(worktree)}</span>}
        {age && <span>made {age}</span>}
      </p>
      {merging && (
        <WorktreeMergeDialog
          session={props.session}
          worktree={worktree}
          onClose={() => setMerging(false)}
        />
      )}
      <WorktreeDialogs
        dialog={dialog}
        session={props.session}
        conversationId={worktree.conversation_id}
        worktree={worktree}
        onClose={() => setDialog({ kind: "none" })}
      />
    </li>
  );
}
