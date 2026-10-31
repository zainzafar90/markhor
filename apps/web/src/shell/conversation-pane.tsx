import { lazy, Suspense, useCallback, useMemo, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { useConversationRename } from "../conversations/use-conversation-rename.ts";
import { FindContext } from "../find/find-context.ts";
import { openFind } from "../find/use-find-hotkey.ts";
import { useChatFind } from "../find/use-chat-find.ts";
import { ImportBanner, TerminalWarning } from "../import/import-banner.tsx";
import { ShareStartContext } from "../share/share-open.ts";
import { ScheduleChatClock } from "../schedule/schedule-chat-clock.tsx";
import { QueueBanner } from "../queue/queue-banner.tsx";
import { MoveChatButton } from "../transfer/move-chat-button.tsx";
import { TransferChatBanner } from "../transfer/transfer-chat-banner.tsx";
import { WorktreeSetupSection } from "../worktrees/setup/worktree-setup-section.tsx";
import { ChatHarnessContext } from "../steer/use-steer-turn.ts";
import { TodoPanel } from "../todo/todo-panel.tsx";
import { LazyReplyCommentPopover } from "../markdown/reply-comment-popover-lazy.tsx";
import { TranscriptView } from "../transcript/transcript-view.tsx";
import type { ChatWorkspace } from "./chat-workspace.ts";
import type { PanelTab } from "./panel-memory.ts";
import { Creating, EmptyPane, NotFound } from "./conversation-pane-states.tsx";
import { PaneHeader, type PanelToggle } from "./pane-header.tsx";
import { ConversationComposer } from "./conversation-composer.tsx";
import { useDrawerScope } from "./use-shell-width.ts";
import { useFreshChat } from "./use-fresh-chat.ts";
import { useMarkSeen } from "./use-mark-seen.ts";

const VoiceMode = lazy(() =>
  import("../voice/voice-mode-panel.tsx").then((module) => ({ default: module.VoiceMode })),
);
const ShareDialog = lazy(() =>
  import("../share/share-dialog.tsx").then((module) => ({ default: module.ShareDialog })),
);

export type PaneProps = {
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
  onCreate(): void;
  onAddProject(): void;
  onOpenDrawer: (() => void) | null;
  onSearchProject: (() => void) | null;
  onOpenProject(envKey: string, projectId: string): void;
  onOpenChat(conversationId: string): void;
};

function ConversationView(props: {
  conversationId: string;
  summary: ConversationSummary | null;
  workspace: ChatWorkspace;
  panel: PanelToggle;
  onOpenDrawer: (() => void) | null;
  onSearchProject: (() => void) | null;
  onOpenProject(envKey: string, projectId: string): void;
  onOpenChat(conversationId: string): void;
}): ReactElement {
  const { sync } = useAppSession();
  const store = useMemo(() => sync.view(props.conversationId), [sync, props.conversationId]);
  const rename = useConversationRename();
  const find = useChatFind(store);
  const [voiceSlot, setVoiceSlot] = useState<HTMLElement | null>(null);
  const [share, setShare] = useState<{ fromOrdinal: number | null } | null>(null);
  const startShare = useCallback((fromOrdinal: number | null) => setShare({ fromOrdinal }), []);
  const desktop = useDrawerScope() === null;
  const fresh = useFreshChat(store);
  const { summary, workspace } = props;
  const { project } = workspace;

  useMarkSeen(workspace.envKey, props.conversationId, summary, store);

  return (
    <>
      <PaneHeader
        crumb={workspace.project?.name ?? null}
        onCrumb={
          project ? () => props.onOpenProject(workspace.envKey, project.project_id) : undefined
        }
        desk={desktop ? { conversationId: props.conversationId, workspace, fresh } : undefined}
        title={summary?.title ?? "Conversation"}
        panel={props.panel}
        onOpenDrawer={props.onOpenDrawer}
        onFind={() => openFind(find)}
        onSearchProject={props.onSearchProject ?? undefined}
        onShare={() => setShare({ fromOrdinal: null })}
        onRename={
          summary ? (title) => rename(workspace.envKey, props.conversationId, title) : undefined
        }
      >
        <ScheduleChatClock conversationId={props.conversationId} />
        <MoveChatButton
          conversationId={props.conversationId}
          title={summary?.title ?? "Conversation"}
          envKey={workspace.envKey}
          summary={summary}
          onOpenChat={props.onOpenChat}
        />
        <Suspense fallback={null}>
          <VoiceMode store={store} defaultModel={summary?.default_model ?? null} slot={voiceSlot} />
        </Suspense>
      </PaneHeader>
      {summary && <QueueBanner summary={summary} />}
      {summary && (
        <TransferChatBanner
          summary={summary}
          envKey={workspace.envKey}
          onOpenChat={props.onOpenChat}
        />
      )}
      <ImportBanner conversationId={props.conversationId} />
      {summary?.worktree_id && <WorktreeSetupSection conversationId={props.conversationId} />}
      <FindContext value={find}>
        <ChatHarnessContext value={summary?.harness ?? null}>
          <ShareStartContext value={startShare}>
            <TranscriptView
              store={store}
              find={find}
              trailing={
                desktop ? <TodoPanel conversationId={props.conversationId} store={store} /> : null
              }
            />
          </ShareStartContext>
          <LazyReplyCommentPopover store={store} />
        </ChatHarnessContext>
      </FindContext>
      {share !== null && (
        <Suspense fallback={null}>
          <ShareDialog
            envKey={workspace.envKey}
            conversationId={props.conversationId}
            title={summary?.title ?? "Conversation"}
            fromOrdinal={share.fromOrdinal}
            onClose={() => setShare(null)}
          />
        </Suspense>
      )}
      <TerminalWarning conversationId={props.conversationId} />
      {!desktop && <TodoPanel conversationId={props.conversationId} store={store} />}
      <div ref={setVoiceSlot} />
      <ConversationComposer
        store={store}
        conversationId={props.conversationId}
        summary={summary}
        workspace={workspace}
        panel={props.panel}
        fresh={fresh}
        desktop={desktop}
      />
    </>
  );
}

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
