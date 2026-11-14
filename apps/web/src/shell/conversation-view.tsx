import { Suspense, useCallback, useEffect, useMemo, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { useConversationRename } from "../conversations/use-conversation-rename.ts";
import { LightboxProvider } from "../lightbox/chat/lightbox-provider.tsx";
import { FindContext } from "../find/find-context.ts";
import { openFind } from "../find/use-find-hotkey.ts";
import { useChatFind } from "../find/use-chat-find.ts";
import { ShareStartContext } from "../share/share-open.ts";
import { ScheduleChatClock } from "../schedule/schedule-chat-clock.tsx";
import { QueueBanner } from "../queue/queue-banner.tsx";
import { MoveChatButton } from "../transfer/move-chat-button.tsx";
import { ChatAcpAgentContext, ChatHarnessContext } from "../steer/use-steer-turn.ts";
import { LazyReplyCommentPopover } from "../markdown/reply-comment/reply-comment-popover-lazy.tsx";
import { BackgroundTasksLine } from "../background/background-tasks-line.tsx";
import { hasBackgroundTasks } from "../background/background-tasks-state.ts";
import { TranscriptView } from "../transcript/view/transcript-view.tsx";
import { usePlanOffOnAllow } from "../plans/use-plan-off-on-allow.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { PaneHeader, type PanelToggle } from "./pane-header.tsx";
import { ConversationComposer } from "./conversation-composer.tsx";
import { useDrawerScope } from "./use-shell-width.ts";
import { TodoPanel, WorktreeSetupSection } from "./chunks/conditional-chunks.ts";
import {
  ImportBannerGate,
  TerminalWarningGate,
  TransferBannerGate,
} from "./chunks/conditional-gates.tsx";
import { useFreshChat } from "./use-fresh-chat.ts";
import { useMarkSeen } from "./use-mark-seen.ts";
import { lazyPane } from "../ui/lazy-pane.tsx";

const VoiceMode = lazyPane(
  () => import("../voice/voice-mode-panel.tsx"),
  (module) => module.VoiceMode,
);
const ShareDialog = lazyPane(
  () => import("../share/share-dialog.tsx"),
  (module) => module.ShareDialog,
);

export function ConversationView(props: {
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

  useEffect(() => sync.hold(props.conversationId), [sync, props.conversationId]);

  usePlanOffOnAllow(store);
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
    <LightboxProvider store={store}>
      <PaneHeader
        crumb={workspace.project?.name ?? null}
        onCrumb={
          project ? () => props.onOpenProject(workspace.envKey, project.project_id) : undefined
        }
        desk={desktop ? { conversationId: props.conversationId, workspace, fresh } : undefined}
        title={summary?.title ?? "Conversation"}
        backgroundTasks={hasBackgroundTasks(summary)}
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
        <TransferBannerGate
          summary={summary}
          envKey={workspace.envKey}
          onOpenChat={props.onOpenChat}
        />
      )}
      <ImportBannerGate conversationId={props.conversationId} store={store} />
      {summary?.worktree_id && <WorktreeSetupSection conversationId={props.conversationId} />}
      <FindContext value={find}>
        <ChatHarnessContext value={summary?.harness ?? null}>
          <ChatAcpAgentContext value={summary?.acp_agent}>
            <ShareStartContext value={startShare}>
              <TranscriptView
                store={store}
                find={find}
                tail={<BackgroundTasksLine summary={summary} />}
                trailing={
                  desktop ? <TodoPanel conversationId={props.conversationId} store={store} /> : null
                }
              />
            </ShareStartContext>
            <LazyReplyCommentPopover store={store} />
          </ChatAcpAgentContext>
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
      <TerminalWarningGate conversationId={props.conversationId} store={store} />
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
    </LightboxProvider>
  );
}
