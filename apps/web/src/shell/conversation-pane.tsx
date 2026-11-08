import type { ReactElement } from "react";

import type { CreationState } from "../conversations/use-conversation-creator.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import type { PanelTab } from "./panel-memory.ts";
import { Creating, EmptyPane, NotFound } from "./conversation-pane-states.tsx";
import type { MainView } from "./use-main-view.ts";
import { ConversationView } from "./conversation-view.tsx";

type PaneProps = {
  conversationId: string | null;
  workspace: ChatWorkspace | null;
  creation: CreationState | undefined;
  /* every environment answered, so a miss is real */
  lookupDone: boolean;
  panelOpen: boolean;
  onTogglePanel(): void;
  onOpenSession(): void;
  onOpenTab(tab: PanelTab): void;
  onRetryCreate(conversationId: string): void;
  onOpenView(view: MainView): void;
  onCreate(): void;
  onAddProject(): void;
  onOpenDrawer: (() => void) | null;
  onSearchProject: (() => void) | null;
  onOpenProject(envKey: string, projectId: string): void;
  onOpenChat(conversationId: string): void;
};

export function ConversationPane(props: PaneProps): ReactElement {
  const { conversationId, creation, workspace } = props;

  if (conversationId === null || workspace === null) {
    return (
      <EmptyPane
        onCreate={props.onCreate}
        onAddProject={props.onAddProject}
        onOpenDrawer={props.onOpenDrawer}
      />
    );
  }

  if (creation) {
    return (
      <Creating
        conversationId={conversationId}
        creation={creation}
        onRetryCreate={props.onRetryCreate}
        onOpenView={props.onOpenView}
        onOpenDrawer={props.onOpenDrawer}
      />
    );
  }

  if (props.lookupDone && workspace.summary === null) {
    return <NotFound onCreate={props.onCreate} onOpenDrawer={props.onOpenDrawer} />;
  }

  return (
    <ConversationView
      key={conversationId}
      conversationId={conversationId}
      summary={workspace.summary}
      workspace={workspace}
      panel={{
        open: props.panelOpen,
        toggle: props.onTogglePanel,
        openSession: props.onOpenSession,
        openTab: props.onOpenTab,
      }}
      onOpenDrawer={props.onOpenDrawer}
      onSearchProject={props.onSearchProject}
      onOpenProject={props.onOpenProject}
      onOpenChat={props.onOpenChat}
    />
  );
}
