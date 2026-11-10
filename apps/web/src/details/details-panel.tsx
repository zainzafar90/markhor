import type { ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { selectConversation } from "../conversations/use-selected-conversation.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import type { EnvStatus } from "../environments/environment-status.ts";
import { SessionDetails } from "../git/session-details.tsx";
import type { DiffLoad } from "../git/use-diff.ts";
import type { GitBar } from "../git/use-git-status.ts";
import { ScriptsCard } from "../scripts/scripts-card.tsx";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { PanelTab } from "../shell/panel-memory.ts";
import { PanelTabStrip } from "../shell/panel-tabs.tsx";
import { DetailsAgents } from "./details-agents.tsx";
import { DetailsChanges } from "./details-changes.tsx";
import { DetailsConnectors } from "./details-connectors.tsx";
import { DetailsContext } from "./details-context.tsx";
import { DetailsDevServer } from "./details-dev-server.tsx";
import { DetailsEnvironment } from "./details-environment.tsx";
import { DetailsFold } from "./details-fold.tsx";
import { DetailsTodos } from "./details-todos.tsx";
import { WorktreeRows } from "./details-worktree-rows.tsx";

type DetailsPanelProps = {
  conversationId: string;
  workspace: ChatWorkspace;
  projectId: string | null;
  status: EnvStatus;
  worktree: WorktreeStatus | null;
  branch: string | null;
  diff: DiffLoad | undefined;
  bar: GitBar;
  onOpenDiff(): void;
  onOpenPr(): void;
  onOpenTab(tab: PanelTab): void;
  onOpenPreview(url: string): void;
  onClose(): void;
};

function MoreSection(props: DetailsPanelProps): ReactElement {
  const { workspace, projectId, conversationId, worktree } = props;

  return (
    <DetailsFold title="Session" storageKey="markhor.details.session-open" startOpen={false}>
      {projectId && (
        <ScriptsCard
          conversationId={conversationId}
          projectId={projectId}
          onOpenPreview={props.onOpenPreview}
        />
      )}
      {worktree?.kind === "folder" && (
        <WorktreeRows worktree={worktree} status={props.bar.status} />
      )}
      <SessionDetails conversationId={conversationId} workspace={workspace} worktree={worktree} />
    </DetailsFold>
  );
}

export function DetailsPanel(props: DetailsPanelProps): ReactElement {
  const { conversationId, workspace, projectId } = props;

  return (
    <aside className="session-panel details-panel" aria-label="Details">
      <header className="session-panel-head">
        <PanelTabStrip />
        <button
          type="button"
          className="icon-button"
          aria-label="Close details"
          onClick={props.onClose}
        >
          <CloseIcon size={14} />
        </button>
      </header>
      <div className="session-panel-body">
        <DetailsEnvironment
          conversationId={conversationId}
          workspace={workspace}
          status={props.status}
          worktree={props.worktree}
          branch={props.branch}
          bar={props.bar}
          inProject={projectId !== null}
        />
        <DetailsContext
          key={`context:${conversationId}`}
          conversationId={conversationId}
          listed={workspace.summary !== null}
        />
        <DetailsConnectors
          key={`connectors:${conversationId}`}
          conversationId={conversationId}
          listed={workspace.summary !== null}
          harness={workspace.summary?.harness ?? null}
        />
        <DetailsChanges
          conversationId={conversationId}
          title={workspace.summary?.title ?? "Changes"}
          envLabel={workspace.envLabel}
          online={props.status === "online"}
          canSwitch={props.worktree?.kind !== "folder"}
          bar={props.bar}
          load={props.diff}
          onOpenDiff={props.onOpenDiff}
          onOpenPr={props.onOpenPr}
        />
        <DetailsTodos conversationId={conversationId} />
        <DetailsAgents conversationId={conversationId} onOpen={selectConversation} />
        <DetailsDevServer conversationId={conversationId} onOpenTab={props.onOpenTab} />
        <MoreSection {...props} />
      </div>
    </aside>
  );
}
