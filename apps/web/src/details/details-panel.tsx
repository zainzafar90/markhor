import type { ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { selectConversation } from "../conversations/use-selected-conversation.ts";
import type { WorktreeStatus } from "../contract/worktree-contract.ts";
import type { EnvStatus } from "../environments/environment-status.ts";
import { SessionDetails } from "../git/session-details.tsx";
import { ShipBar } from "../git/ship-bar.tsx";
import type { DiffLoad } from "../git/use-diff.ts";
import type { GitBar } from "../git/use-git-status.ts";
import { ScriptsCard } from "../scripts/scripts-card.tsx";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import type { PanelTab } from "../shell/panel-memory.ts";
import { DetailsAgents } from "./details-agents.tsx";
import { DetailsChanges } from "./details-changes.tsx";
import { DetailsContext } from "./details-context.tsx";
import { DetailsDevServer } from "./details-dev-server.tsx";
import { DetailsFold } from "./details-fold.tsx";
import { DetailsTodos } from "./details-todos.tsx";
import { DetailsWorktree } from "./details-worktree.tsx";

export type DetailsPanelProps = {
  conversationId: string;
  workspace: ChatWorkspace;
  projectId: string | null;
  status: EnvStatus;
  worktree: WorktreeStatus | null;
  branch: string | null;
  base: string | null;
  diff: DiffLoad | undefined;
  diffLoading: boolean;
  bar: GitBar;
  onOpenDiff(): void;
  onOpenPr(): void;
  onOpenFiles(): void;
  onOpenTab(tab: PanelTab): void;
  onOpenPreview(url: string): void;
  onClose(): void;
};

/* every action the old panel had lives in the last section */
function MoreSection(props: DetailsPanelProps): ReactElement {
  const { workspace, projectId, conversationId } = props;

  return (
    <DetailsFold title="Session">
      <div className="details-actions">
        <button type="button" className="button small" onClick={props.onOpenFiles}>
          Files
        </button>
        <button type="button" className="button small" onClick={() => props.onOpenTab("terminal")}>
          Terminal
        </button>
        <button type="button" className="button small" onClick={() => props.onOpenTab("preview")}>
          Preview
        </button>
      </div>
      <ShipBar
        conversationId={conversationId}
        title={workspace.summary?.title ?? "Changes"}
        envLabel={workspace.envLabel}
        online={props.status === "online"}
        bar={props.bar}
        canSwitch={props.worktree?.kind !== "folder"}
        onOpenPr={props.onOpenPr}
      />
      {projectId && (
        <ScriptsCard
          conversationId={conversationId}
          projectId={projectId}
          onOpenPreview={props.onOpenPreview}
        />
      )}
      <SessionDetails
        conversationId={conversationId}
        workspace={workspace}
        status={props.status}
        worktree={props.worktree}
        branch={props.branch}
        base={props.base}
      />
    </DetailsFold>
  );
}

/* desktop session panel: context, agents, to-dos, changes, dev server */
export function DetailsPanel(props: DetailsPanelProps): ReactElement {
  const { conversationId, workspace, projectId } = props;

  return (
    <aside className="session-panel details-panel" aria-label="Details">
      <header className="session-panel-head">
        <h2 className="details-title">Details</h2>
        <kbd className="details-kbd">⌘I</kbd>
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
        <DetailsContext
          key={conversationId}
          conversationId={conversationId}
          listed={workspace.summary !== null}
        />
        <DetailsAgents conversationId={conversationId} onOpen={selectConversation} />
        <DetailsTodos conversationId={conversationId} />
        <DetailsChanges
          load={props.diff}
          loading={props.diffLoading}
          envLabel={workspace.envLabel}
          onOpenDiff={props.onOpenDiff}
        />
        <DetailsDevServer conversationId={conversationId} onOpenTab={props.onOpenTab} />
        <DetailsWorktree
          conversationId={conversationId}
          worktree={props.worktree}
          status={props.bar.status}
          inProject={projectId !== null}
        />
        <MoreSection {...props} />
      </div>
    </aside>
  );
}
