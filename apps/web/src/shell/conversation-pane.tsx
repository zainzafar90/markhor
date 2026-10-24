import { useMemo, type ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { Composer } from "../composer/composer.tsx";
import type { CreationState } from "../conversations/use-conversation-creator.ts";
import { useConversationRename } from "../conversations/use-conversation-rename.ts";
import { useConversations } from "../conversations/use-conversations.ts";
import { QueueBanner } from "../queue/queue-banner.tsx";
import { TranscriptView } from "../transcript/transcript-view.tsx";
import { PaneHeader } from "./pane-header.tsx";

export type PaneProps = {
  conversationId: string | null;
  creation: CreationState | undefined;
  onRetryCreate(conversationId: string): void;
  onCreate(): void;
  onOpenDrawer: (() => void) | null;
};

function ConversationView(props: {
  conversationId: string;
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  const { sync } = useAppSession();
  const store = useMemo(() => sync.transcript(props.conversationId), [sync, props.conversationId]);
  const conversations = useConversations();
  const summary = conversations.data?.find((item) => item.conversation_id === props.conversationId);
  const rename = useConversationRename();

  return (
    <>
      <PaneHeader
        title={summary?.title ?? "Conversation"}
        harness={summary?.harness ?? null}
        onOpenDrawer={props.onOpenDrawer}
        onRename={summary ? (title) => rename(props.conversationId, title) : undefined}
      />
      {summary && <QueueBanner summary={summary} />}
      <TranscriptView store={store} />
      <Composer
        store={store}
        conversationId={props.conversationId}
        harness={summary?.harness ?? null}
      />
    </>
  );
}

function NotFound(props: { onCreate(): void; onOpenDrawer: (() => void) | null }): ReactElement {
  return (
    <>
      <PaneHeader title="Not found" onOpenDrawer={props.onOpenDrawer} />
      <section className="pane-empty">
        <h1>Conversation not found</h1>
        <p>This server has no conversation at this link.</p>
        <button type="button" className="button primary" onClick={props.onCreate}>
          New chat
        </button>
      </section>
    </>
  );
}

export function ConversationPane(props: PaneProps): ReactElement {
  const { conversationId, creation } = props;
  const conversations = useConversations();

  if (conversationId === null) {
    return (
      <>
        <PaneHeader title="Zenro" onOpenDrawer={props.onOpenDrawer} />
        <section className="pane-empty">
          <h1>No conversation open</h1>
          <p>Start a chat with a local coding agent.</p>
          <button type="button" className="button primary" onClick={props.onCreate}>
            New chat
          </button>
        </section>
      </>
    );
  }

  if (creation) {
    return (
      <>
        <PaneHeader title="New chat" harness={creation.harness} onOpenDrawer={props.onOpenDrawer} />
        <section className="pane-empty" role={creation.kind === "failed" ? "alert" : "status"}>
          {creation.kind === "creating" ? (
            <p>Creating the conversation…</p>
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

  const known = conversations.data?.some((item) => item.conversation_id === conversationId);

  if (conversations.isSuccess && !known) {
    return <NotFound onCreate={props.onCreate} onOpenDrawer={props.onOpenDrawer} />;
  }

  return (
    <ConversationView
      key={conversationId}
      conversationId={conversationId}
      onOpenDrawer={props.onOpenDrawer}
    />
  );
}
