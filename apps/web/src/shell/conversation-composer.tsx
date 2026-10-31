import type { ReactElement } from "react";

import { Composer } from "../composer/composer.tsx";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { ChatChipsRow } from "./chat-chips-row.tsx";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { ComposerDock, FreshHeadline, FreshRow } from "./fresh-chat-stage.tsx";
import type { PanelToggle } from "./pane-header.tsx";

/* centred with a headline until the first send, then at the bottom */
export function ConversationComposer(props: {
  store: TranscriptStore;
  conversationId: string;
  summary: ConversationSummary | null;
  workspace: ChatWorkspace;
  panel: PanelToggle;
  fresh: boolean;
  desktop: boolean;
}): ReactElement {
  const { summary, fresh } = props;

  return (
    <ComposerDock fresh={fresh}>
      {fresh && <FreshHeadline />}
      <Composer
        store={props.store}
        conversationId={props.conversationId}
        harness={summary?.harness ?? null}
        defaultModel={summary?.default_model ?? null}
        controls={summary}
        workspace={props.workspace}
      />
      {props.desktop && !fresh && (
        <div className="chat-status-row">
          <ChatChipsRow
            conversationId={props.conversationId}
            projectId={summary?.project_id ?? null}
            onOpenDiff={() => props.panel.openTab("diff")}
            onOpenPreview={() => props.panel.openTab("preview")}
          />
        </div>
      )}
      {fresh && (
        <FreshRow
          conversationId={props.conversationId}
          workspace={props.workspace}
          onOpenFiles={() => props.panel.openTab("files")}
        />
      )}
    </ComposerDock>
  );
}
