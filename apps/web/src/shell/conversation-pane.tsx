import { lazy, Suspense, useCallback, useMemo, useState, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { EMPTY_FRAME, StateArt } from "../art/state-art.tsx";
import { Composer } from "../composer/composer.tsx";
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
import { SetupRunBlock } from "../scripts/setup-run-block.tsx";
import { ChatHarnessContext } from "../steer/use-steer-turn.ts";
import { TodoPanel } from "../todo/todo-panel.tsx";
import { ReplyCommentPopover } from "../markdown/reply-comment-popover.tsx";
import { TranscriptView } from "../transcript/transcript-view.tsx";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { PaneHeader, type PanelToggle } from "./pane-header.tsx";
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
  onRetryCreate(conversationId: string): void;
  onCreate(): void;
  onOpenDrawer: (() => void) | null;
  onSearchProject: (() => void) | null;
};

function ConversationView(props: {
  conversationId: string;
  summary: ConversationSummary | null;
  workspace: ChatWorkspace;
  panel: PanelToggle;
  onOpenDrawer: (() => void) | null;
  onSearchProject: (() => void) | null;
}): ReactElement {
  const { sync } = useAppSession();
  const store = useMemo(() => sync.view(props.conversationId), [sync, props.conversationId]);
  const rename = useConversationRename();
  const find = useChatFind(store);
  const [voiceSlot, setVoiceSlot] = useState<HTMLElement | null>(null);
  const [share, setShare] = useState<{ fromOrdinal: number | null } | null>(null);
  const startShare = useCallback((fromOrdinal: number | null) => setShare({ fromOrdinal }), []);
  const { summary, workspace } = props;

  useMarkSeen(workspace.envKey, props.conversationId, summary, store);

  return (
    <>
      <PaneHeader
        crumb={workspace.project?.name ?? null}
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
        <Suspense fallback={null}>
          <VoiceMode store={store} defaultModel={summary?.default_model ?? null} slot={voiceSlot} />
        </Suspense>
      </PaneHeader>
      {summary && <QueueBanner summary={summary} />}
      <ImportBanner conversationId={props.conversationId} />
      {summary?.worktree_id && <SetupRunBlock conversationId={props.conversationId} />}
      <FindContext value={find}>
        <ChatHarnessContext value={summary?.harness ?? null}>
          <ShareStartContext value={startShare}>
            <TranscriptView store={store} find={find} />
          </ShareStartContext>
          <ReplyCommentPopover store={store} />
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
      <TodoPanel conversationId={props.conversationId} store={store} />
      <div ref={setVoiceSlot} />
      <Composer
        store={store}
        conversationId={props.conversationId}
        harness={summary?.harness ?? null}
        defaultModel={summary?.default_model ?? null}
        controls={summary}
        workspace={workspace}
      />
    </>
  );
}

function NotFound(props: { onCreate(): void; onOpenDrawer: (() => void) | null }): ReactElement {
  return (
    <>
      <PaneHeader title="Not found" onOpenDrawer={props.onOpenDrawer} />
      <StateArt art={EMPTY_FRAME} title="This chat isn't here" className="pane-empty">
        <p>The link may be old, or the chat lives on another server.</p>
        <button type="button" className="button primary" onClick={props.onCreate}>
          New chat
        </button>
      </StateArt>
    </>
  );
}

function Creating(props: PaneProps & { conversationId: string; creation: CreationState }) {
  const { creation, conversationId } = props;

  return (
    <>
      <PaneHeader title="New chat" harness={creation.harness} onOpenDrawer={props.onOpenDrawer} />
      <section className="pane-empty" role={creation.kind === "failed" ? "alert" : "status"}>
        {creation.kind === "creating" ? (
          <p>
            {creation.mode === "worktree" ? "Making a worktree…" : "Creating the conversation…"}
          </p>
        ) : (
          <>
            <p>The conversation was not created: {creation.message}</p>
            <button
              type="button"
              className="button"
              onClick={() => props.onRetryCreate(conversationId)}
            >
              Try again
            </button>
          </>
        )}
      </section>
    </>
  );
}

export function ConversationPane(props: PaneProps): ReactElement {
  const { conversationId, creation, workspace } = props;

  if (conversationId === null || workspace === null) {
    return (
      <>
        <PaneHeader title="Zenro" onOpenDrawer={props.onOpenDrawer} />
        <StateArt art={EMPTY_FRAME} title="No chat open" className="pane-empty">
          <p>Start one with a local coding agent, or pick a project on the left.</p>
          <button type="button" className="button primary" onClick={props.onCreate}>
            New chat
          </button>
        </StateArt>
      </>
    );
  }

  if (creation) {
    return <Creating {...props} conversationId={conversationId} creation={creation} />;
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
      panel={{ open: props.panelOpen, toggle: props.onTogglePanel }}
      onOpenDrawer={props.onOpenDrawer}
      onSearchProject={props.onSearchProject}
    />
  );
}
