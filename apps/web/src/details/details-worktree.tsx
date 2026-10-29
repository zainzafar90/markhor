import type { ReactElement, ReactNode } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { GitStatusReply } from "../contract/git-status-contract.ts";
import type { WorktreeStatus } from "../contract/worktree-contract.ts";
import { CopyButton } from "./details-copy-button.tsx";
import { WorktreeDialogs, useWorktreeDialog } from "../worktrees/actions/worktree-dialogs.tsx";
import {
  OPEN_FOLDER_UNAVAILABLE,
  canOpenFolder,
  openFolder,
} from "../worktrees/actions/worktree-folder.ts";
import { aheadBehind } from "../worktrees/worktree-labels.ts";
import { sizeLabel } from "../worktrees/worktree-size.ts";
import "./details-worktree.css";
import { DetailsSection } from "./details-section.tsx";

function Row(props: { label: string; children: ReactNode }): ReactElement {
  return (
    <div className="wt-row">
      <dt>{props.label}</dt>
      <dd>{props.children}</dd>
    </div>
  );
}

function WorktreeRows(props: {
  worktree: WorktreeStatus;
  status: GitStatusReply | null;
}): ReactElement {
  const { worktree, status } = props;
  const dirty = worktree.uncommitted ?? status?.uncommitted ?? null;

  return (
    <dl className="wt-rows">
      <Row label="Branch">
        <span className="wt-value">{worktree.branch}</span>
        <CopyButton text={worktree.branch} label="Copy branch name" />
      </Row>
      <Row label="Base">
        <span className="wt-value">{worktree.base_branch}</span>
      </Row>
      <Row label="Ahead / behind">{aheadBehind(status?.ahead ?? null, status?.behind ?? null)}</Row>
      <Row label="Uncommitted">{dirty === null ? "unknown" : `${dirty} files`}</Row>
      <Row label="PR">
        {worktree.pr_url ? (
          <a href={worktree.pr_url} target="_blank" rel="noreferrer">
            #{worktree.pr_number ?? "?"} ↗
          </a>
        ) : (
          "none yet"
        )}
      </Row>
      <Row label="Size">{sizeLabel(worktree)}</Row>
      <Row label="Path">
        <span className="wt-value wt-path" title={worktree.path}>
          {worktree.path}
        </span>
        <CopyButton text={worktree.path} label="Copy worktree path" />
      </Row>
    </dl>
  );
}

/* in a worktree: facts and actions; in the checkout: one way out */
export function DetailsWorktree(props: {
  conversationId: string;
  worktree: WorktreeStatus | null;
  status: GitStatusReply | null;
  inProject: boolean;
}): ReactElement | null {
  const session = useAppSession();
  const [dialog, setDialog] = useWorktreeDialog();
  const { worktree } = props;
  const inFolder = worktree?.kind === "folder";

  if (!inFolder && !props.inProject) {
    return null;
  }

  const openable = canOpenFolder();

  return (
    <DetailsSection title="Worktree" aside={inFolder ? worktree.state : "local checkout"}>
      {inFolder && <WorktreeRows worktree={worktree} status={props.status} />}
      <div className="details-actions">
        {inFolder ? (
          <>
            <button
              type="button"
              className="button small"
              disabled={!openable}
              title={openable ? undefined : OPEN_FOLDER_UNAVAILABLE}
              onClick={() => openFolder(worktree.path)}
            >
              Open folder
            </button>
            <button
              type="button"
              className="button small"
              disabled={worktree.pr_number !== null}
              title={worktree.pr_number === null ? undefined : "A PR exists, so the name is fixed."}
              onClick={() => setDialog({ kind: "rename" })}
            >
              Rename branch
            </button>
            <button
              type="button"
              className="button small"
              onClick={() => setDialog({ kind: "move", direction: "local" })}
            >
              Move to local
            </button>
            <button
              type="button"
              className="button small danger"
              onClick={() => setDialog({ kind: "remove" })}
            >
              Remove
            </button>
          </>
        ) : (
          <button
            type="button"
            className="button small"
            onClick={() => setDialog({ kind: "move", direction: "worktree" })}
          >
            Move to a new worktree
          </button>
        )}
      </div>
      <WorktreeDialogs
        dialog={dialog}
        session={session}
        conversationId={props.conversationId}
        worktree={worktree}
        onClose={() => setDialog({ kind: "none" })}
      />
    </DetailsSection>
  );
}
