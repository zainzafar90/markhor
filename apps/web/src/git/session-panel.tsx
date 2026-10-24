import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { CloseIcon } from "../art/icon.tsx";
import type { WorktreeStatus } from "../contract/worktree-contract.ts";
import { ENV_STATUS_LABEL } from "../environments/environment-status.ts";
import { useEnvironmentStatuses } from "../environments/environments-context.tsx";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { worktreesQuery } from "../worktrees/use-worktrees.ts";
import { WORKTREE_STATE_LABEL, worktreeCounts } from "../worktrees/worktree-labels.ts";
import { ChangesCard } from "./changes-card.tsx";
import { PanelCard } from "./panel-card.tsx";
import { diffQuery } from "./use-diff.ts";

function WorktreeCard(props: { worktree: WorktreeStatus }): ReactElement {
  const { worktree } = props;

  return (
    <PanelCard
      title="Worktree"
      aside={
        <span className={`state-pill state-${worktree.state}`}>
          {WORKTREE_STATE_LABEL[worktree.state]}
        </span>
      }
    >
      <p className="panel-line tabular">{worktreeCounts(worktree)}</p>
      {worktree.kind === "branch" && (
        <p className="panel-muted">A PR branch in the project folder, no folder of its own.</p>
      )}
    </PanelCard>
  );
}

function FolderCard(props: {
  workspace: ChatWorkspace;
  worktree: WorktreeStatus | null;
}): ReactElement {
  const { project } = props.workspace;
  const folder = props.worktree?.kind === "folder" ? props.worktree.path : project?.path;

  return (
    <PanelCard title="Folder">
      {folder ? (
        <p className="panel-path">{folder}</p>
      ) : (
        <p className="panel-muted">A scratch folder of its own, outside any project.</p>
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

export function SessionPanel(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenDiff(): void;
  onClose(): void;
}): ReactElement {
  const session = useAppSession();
  const statuses = useEnvironmentStatuses();
  const { workspace, conversationId } = props;
  const projectId = workspace.summary?.project_id ?? null;
  const worktrees = useQuery({
    ...worktreesQuery(session, projectId),
    enabled: projectId !== null,
  });
  /* scratch folders have no git; skip the call */
  const diff = useQuery({ ...diffQuery(session, conversationId), enabled: projectId !== null });
  const worktree =
    worktrees.data?.worktrees.find((each) => each.conversation_id === conversationId) ??
    workspace.worktree;
  const status = statuses.get(workspace.envKey) ?? "connecting";
  const loaded = diff.data?.kind === "ok" ? diff.data.diff : null;
  const branch = loaded?.branch ?? worktree?.branch ?? null;
  const base = loaded?.base_branch ?? worktree?.base_branch ?? null;

  return (
    <aside className="session-panel" aria-label="Session">
      <header className="session-panel-head">
        <h2>Session</h2>
        <button
          type="button"
          className="icon-button"
          aria-label="Close session panel"
          onClick={props.onClose}
        >
          <CloseIcon size={16} />
        </button>
      </header>
      <div className="session-panel-body">
        <PanelCard
          title="Environment"
          aside={<span className={`env-dot env-dot-${status}`} aria-hidden="true" />}
        >
          <p className="panel-line">
            {workspace.envLabel}
            <span className="panel-muted"> · {ENV_STATUS_LABEL[status]}</span>
          </p>
        </PanelCard>
        <FolderCard workspace={workspace} worktree={worktree} />
        {branch && (
          <PanelCard title="Branch">
            <p className="panel-line panel-mono">
              {branch}
              {base && base !== branch && <span className="panel-muted"> → {base}</span>}
            </p>
          </PanelCard>
        )}
        {worktree && <WorktreeCard worktree={worktree} />}
        <ChangesCard
          load={projectId === null ? undefined : diff.data}
          loading={diff.isPending && projectId !== null}
          title={workspace.summary?.title ?? "Changes"}
          prUrl={worktree?.pr_url ?? null}
          envLabel={workspace.envLabel}
          onOpenDiff={props.onOpenDiff}
        />
      </div>
    </aside>
  );
}
