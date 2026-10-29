import { useQuery } from "@tanstack/react-query";
import { Suspense, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useEnvironmentStatuses } from "../environments/environments-context.tsx";
import { diffQuery } from "../git/use-diff.ts";
import { useGitStatus } from "../git/use-git-status.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { BranchChip } from "../worktrees/chip/branch-chip.tsx";
import { AgentsChip, ContextChip } from "./pane-header-chips.tsx";
import "../styles/desktop-header.css";
import { lazyPane } from "../ui/lazy-pane.tsx";

const HeaderShip = lazyPane(
  () => import("./pane-header-ship.tsx"),
  (module) => module.HeaderShip,
);

/* desktop only: chips and ship buttons before the actions */
export function DeskHeaderTools(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  onOpenSession(): void;
}): ReactElement {
  const session = useAppSession();
  const statuses = useEnvironmentStatuses();
  const { workspace, conversationId } = props;
  const projectId = workspace.summary?.project_id ?? null;
  /* scratch folders have no git; skip the call */
  const diff = useQuery({ ...diffQuery(session, conversationId), enabled: projectId !== null });
  const bar = useGitStatus(conversationId, projectId !== null && diff.data?.kind === "ok");

  return (
    <div className="header-desk">
      <ContextChip
        conversationId={conversationId}
        listed={workspace.summary !== null}
        onOpen={props.onOpenSession}
      />
      <AgentsChip count={workspace.runningAgents} onOpen={props.onOpenSession} />
      <BranchChip
        conversationId={conversationId}
        status={bar.status}
        worktree={workspace.worktree}
        inProject={projectId !== null}
        onOpenDetails={props.onOpenSession}
      />
      <Suspense fallback={null}>
        <HeaderShip
          conversationId={conversationId}
          title={workspace.summary?.title ?? "Changes"}
          envLabel={workspace.envLabel}
          online={(statuses.get(workspace.envKey) ?? "connecting") === "online"}
          bar={bar}
        />
      </Suspense>
    </div>
  );
}
