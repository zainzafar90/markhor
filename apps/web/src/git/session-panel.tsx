import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { CloseIcon } from "../art/icon.tsx";
import { DetailsPanel } from "../details/details-panel.tsx";
import { ContextCard } from "../context/context-card.tsx";
import { useEnvironmentStatuses } from "../environments/environments-context.tsx";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { PanelTab } from "../shell/panel-memory.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { ScriptsCard } from "../scripts/scripts-card.tsx";
import { worktreesQuery } from "../worktrees/use-worktrees.ts";
import { ChangesCard } from "./changes-card.tsx";
import { SessionDetails } from "./session-details.tsx";
import { diffQuery } from "./use-diff.ts";
import { useGitStatus } from "./use-git-status.ts";

export function SessionPanel(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenDiff(): void;
  onOpenPr(): void;
  onOpenFiles(): void;
  onOpenTab(tab: PanelTab): void;
  onOpenPreview(url: string): void;
  onClose(): void;
}): ReactElement {
  const session = useAppSession();
  const desktop = useDrawerScope() === null;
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
  /* the panel mounts only while open, so a closed one makes no git calls */
  const bar = useGitStatus(conversationId, projectId !== null && diff.data?.kind === "ok");
  const loaded = diff.data?.kind === "ok" ? diff.data.diff : null;
  const branch = loaded?.branch ?? worktree?.branch ?? null;
  const base = loaded?.base_branch ?? worktree?.base_branch ?? null;

  if (desktop) {
    return (
      <DetailsPanel
        {...props}
        projectId={projectId}
        status={status}
        worktree={worktree}
        branch={branch}
        base={base}
        diff={projectId === null ? undefined : diff.data}
        diffLoading={diff.isPending && projectId !== null}
        bar={bar}
      />
    );
  }

  return (
    <aside className="session-panel" aria-label="Session">
      <header className="session-panel-head">
        <h2 className="label">Session</h2>
        <button type="button" className="button small" onClick={props.onOpenFiles}>
          Files
        </button>
        <button type="button" className="button small" onClick={() => props.onOpenTab("terminal")}>
          Terminal
        </button>
        <button type="button" className="button small" onClick={() => props.onOpenTab("preview")}>
          Preview
        </button>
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
        <SessionDetails
          conversationId={conversationId}
          workspace={workspace}
          status={status}
          worktree={worktree}
          branch={branch}
          base={base}
        />
        {projectId && (
          <ScriptsCard
            conversationId={conversationId}
            projectId={projectId}
            onOpenPreview={props.onOpenPreview}
          />
        )}
        <ContextCard
          key={conversationId}
          conversationId={conversationId}
          listed={workspace.summary !== null}
        />
        <ChangesCard
          conversationId={conversationId}
          load={projectId === null ? undefined : diff.data}
          loading={diff.isPending && projectId !== null}
          title={workspace.summary?.title ?? "Changes"}
          envLabel={workspace.envLabel}
          online={status === "online"}
          bar={bar}
          canSwitch={worktree?.kind !== "folder"}
          onOpenDiff={props.onOpenDiff}
          onOpenPr={props.onOpenPr}
        />
      </div>
    </aside>
  );
}
