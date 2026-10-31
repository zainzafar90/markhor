import type { ReactElement, ReactNode } from "react";

import { ArrowIcon } from "../art/arrow-icons.tsx";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { ENV_STATUS_LABEL, type EnvStatus } from "../environments/environment-status.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { ChatUsageRow } from "../usage/chat-usage-row.tsx";
import { WarmChatRow } from "../warm/warm-chat-row.tsx";
import { WORKTREE_STATE_LABEL, worktreeCounts } from "../worktrees/worktree-labels.ts";
import { PanelCard } from "./panel-card.tsx";

function DetailRow(props: { label: string; children: ReactNode }): ReactElement {
  return (
    <div className="detail-row">
      <dt className="label">{props.label}</dt>
      <dd>{props.children}</dd>
    </div>
  );
}

/* label/value rows: environment, folder, branch, worktree */
export function SessionDetails(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  status: EnvStatus;
  worktree: WorktreeStatus | null;
  branch: string | null;
  base: string | null;
}): ReactElement {
  const { workspace, worktree, branch, base, status } = props;
  const { project } = workspace;
  const folder = worktree?.kind === "folder" ? worktree.path : project?.path;

  return (
    <PanelCard title="Details">
      <dl className="detail-rows">
        <DetailRow label="Environment">
          <span className={`env-dot env-dot-${status}`} aria-hidden="true" />
          {workspace.envLabel}
          <span className="panel-muted"> · {ENV_STATUS_LABEL[status]}</span>
        </DetailRow>
        <DetailRow label="Folder">
          {folder ? (
            <span className="panel-path">{folder}</span>
          ) : (
            <span className="panel-muted">A scratch folder of its own, outside any project.</span>
          )}
        </DetailRow>
        {branch && (
          <DetailRow label="Branch">
            <span className="panel-mono">
              {branch}
              {base && base !== branch && (
                <span className="panel-muted">
                  {" "}
                  <ArrowIcon to="right" size={11} /> {base}
                </span>
              )}
            </span>
          </DetailRow>
        )}
        <ChatUsageRow
          key={props.conversationId}
          conversationId={props.conversationId}
          listed={workspace.summary !== null}
        />
        <WarmChatRow conversationId={props.conversationId} />
        {worktree && (
          <DetailRow label="Worktree">
            <span className={`state-pill state-${worktree.state}`}>
              {WORKTREE_STATE_LABEL[worktree.state]}
            </span>
            <span className="tabular">{worktreeCounts(worktree)}</span>
          </DetailRow>
        )}
      </dl>
      {worktree?.kind === "branch" && (
        <p className="panel-muted">A PR branch in the project folder, no folder of its own.</p>
      )}
      {project && project.references.length > 0 && (
        <ul className="panel-references" aria-label="Reference folders, read-only">
          {project.references.map((reference) => (
            <li key={reference.path}>
              <span className="panel-path">{reference.path}</span>
              {reference.hint && <span className="panel-muted">{reference.hint}</span>}
            </li>
          ))}
        </ul>
      )}
    </PanelCard>
  );
}
