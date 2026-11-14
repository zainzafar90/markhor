import { useEffect, useMemo, type KeyboardEvent, type ReactElement } from "react";

import { AppSessionContext, useAppSession } from "../../app/app-context.tsx";
import { CloseIcon } from "../../art/icon.tsx";
import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import { LightboxProvider } from "../../lightbox/chat/lightbox-provider.tsx";
import { TranscriptView } from "../../transcript/view/transcript-view.tsx";
import { Tooltip } from "../../ui/tooltip.tsx";
import type { ChatWorkspace } from "../chat-workspace.ts";
import { ConversationComposer } from "../conversation-composer.tsx";
import { ChatAcpAgentContext, ChatHarnessContext } from "../../steer/use-steer-turn.ts";
import { useMarkSeen } from "../use-mark-seen.ts";
import { sideChat } from "./side-chat-store.ts";

function onEscape(event: KeyboardEvent): void {
  if (event.key === "Escape" && !event.defaultPrevented) {
    sideChat.close();
  }
}

/* chips and session stay with the open chat */
const NO_PANEL = {
  open: false,
  toggle: () => undefined,
  openSession: () => undefined,
  openTab: () => undefined,
};

function SideChatBody(props: { conversationId: string; workspace: ChatWorkspace }): ReactElement {
  const { conversationId, workspace } = props;
  const { sync } = useAppSession();
  const store = useMemo(() => sync.view(conversationId), [sync, conversationId]);

  useEffect(() => sync.hold(conversationId), [sync, conversationId]);
  const { summary } = workspace;

  useMarkSeen(workspace.envKey, conversationId, summary, store);

  return (
    <LightboxProvider store={store}>
      <aside className="side-chat" aria-label="Side chat" onKeyDown={onEscape}>
        <header className="pane-header">
          <h2 className="pane-title">{summary?.title ?? "Conversation"}</h2>
          <Tooltip label="Close side chat">
            <button
              type="button"
              className="icon-button"
              aria-label="Close side chat"
              onClick={sideChat.close}
            >
              <CloseIcon size={16} />
            </button>
          </Tooltip>
        </header>
        <ChatHarnessContext value={summary?.harness ?? null}>
          <ChatAcpAgentContext value={summary?.acp_agent}>
            <TranscriptView store={store} find={null} />
          </ChatAcpAgentContext>
        </ChatHarnessContext>
        <ConversationComposer
          store={store}
          conversationId={conversationId}
          summary={summary}
          workspace={workspace}
          panel={NO_PANEL}
          fresh={false}
          desktop={false}
        />
      </aside>
    </LightboxProvider>
  );
}

/* its own environment's session, like the open chat */
export function SideChat(props: {
  conversationId: string;
  workspace: ChatWorkspace;
}): ReactElement | null {
  const environments = useEnvironments();
  const session = sessionFor(environments, props.workspace.envKey);

  if (session === null) {
    return null;
  }

  return (
    <AppSessionContext.Provider value={session}>
      <SideChatBody {...props} />
    </AppSessionContext.Provider>
  );
}
