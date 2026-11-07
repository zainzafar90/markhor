import type { ReactElement } from "react";

import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import type { ChatWorkspace } from "../shell/chat-workspace.ts";
import { ChatUsageRow } from "../usage/chat-usage-row.tsx";
import { WarmChatRow } from "../warm/warm-chat-row.tsx";
import { PanelCard } from "./panel-card.tsx";

export function SessionDetails(props: {
  conversationId: string;
  workspace: ChatWorkspace;
  worktree: WorktreeStatus | null;
}): ReactElement {
  const { workspace, worktree } = props;
  const { project } = workspace;

  return (
    <PanelCard title="Details">
      <dl className="detail-rows">
        <ChatUsageRow
          key={props.conversationId}
          conversationId={props.conversationId}
          listed={workspace.summary !== null}
        />
        <WarmChatRow conversationId={props.conversationId} />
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
