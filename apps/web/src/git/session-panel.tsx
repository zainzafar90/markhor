import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { DetailsPanel } from "../details/details-panel.tsx";
import { useEnvironmentStatuses } from "../environments/environments-context.tsx";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { PanelTab } from "../shell/panel-memory.ts";
import { worktreesQuery } from "../worktrees/use-worktrees.ts";
import { diffQuery } from "./use-diff.ts";
import { useGitStatus } from "./use-git-status.ts";

export function SessionPanel(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenDiff(): void;
  onOpenPr(): void;
  onOpenTab(tab: PanelTab): void;
  onOpenPreview(url: string): void;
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
  /* the panel mounts only while open, so a closed one makes no git calls */
  const bar = useGitStatus(conversationId, projectId !== null && diff.data?.kind === "ok");
  const loaded = diff.data?.kind === "ok" ? diff.data.diff : null;
  const branch = loaded?.branch ?? worktree?.branch ?? null;
  const base = loaded?.base_branch ?? worktree?.base_branch ?? null;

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
