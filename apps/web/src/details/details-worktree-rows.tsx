import type { ReactElement, ReactNode } from "react";

import { ExternalIcon } from "../art/arrow-icons.tsx";
import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { safeWebHref } from "../markdown/parse/markdown-href.ts";
import { WORKTREE_STATE_LABEL, aheadBehind } from "../worktrees/worktree-labels.ts";
import { sizeLabel } from "../worktrees/worktree-size.ts";
import { CopyButton } from "./details-copy-button.tsx";
import "./details-worktree.css";

function Row(props: { label: string; children: ReactNode }): ReactElement {
  return (
    <div className="wt-row">
      <dt>{props.label}</dt>
      <dd>{props.children}</dd>
    </div>
  );
}

export function WorktreeRows(props: {
  worktree: WorktreeStatus;
  status: GitStatusReply | null;
}): ReactElement {
  const { worktree, status } = props;
  const dirty = worktree.uncommitted ?? status?.uncommitted ?? null;
  const prHref = safeWebHref(worktree.pr_url);

  return (
    <dl className="wt-rows">
      <Row label="Branch">
        <span className="wt-value">{worktree.branch}</span>
        <CopyButton text={worktree.branch} label="Copy branch name" />
      </Row>
      <Row label="Base">
        <span className="wt-value">{worktree.base_branch}</span>
      </Row>
      <Row label="State">{WORKTREE_STATE_LABEL[worktree.state]}</Row>
      <Row label="Ahead / behind">{aheadBehind(status?.ahead ?? null, status?.behind ?? null)}</Row>
      <Row label="Uncommitted">{dirty === null ? "unknown" : `${dirty} files`}</Row>
      <Row label="PR">
        {prHref !== null ? (
          <a href={prHref} target="_blank" rel="noreferrer">
            #{worktree.pr_number ?? "?"} <ExternalIcon />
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
