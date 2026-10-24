import type { ZenroApi } from "../api/zenro-api.ts";
import { createOutbox, type Outbox, type OutboxClock } from "../send/send-outbox.ts";
import type { StorageLike } from "../send/send-record.ts";
import { createSyncSession, type SyncSession } from "../sync/sync-session.ts";

export type AppSession = {
  api: ZenroApi;
  sync: SyncSession;
  outbox: Outbox;
  reportUnauthorized(): void;
  dispose(): void;
};

export type AppSessionOptions = {
  api: ZenroApi;
  storage: StorageLike;
  clock: OutboxClock;
  onConversationsChanged(): void;
  onUnauthorized(): void;
};

/* wires sends, transcripts and the event stream */
export function createAppSession(options: AppSessionOptions): AppSession {
  const outbox = createOutbox({
    api: options.api,
    storage: options.storage,
    clock: options.clock,
    onUnauthorized: options.onUnauthorized,
    onRefresh: (target, conversationId) => {
      if (target === "conversation") {
        void sync.transcript(conversationId).load();
      }

      if (target === "conversations") {
        options.onConversationsChanged();
      }
    },
  });

  const sync = createSyncSession({
    api: options.api,
    textFor: outbox.textFor,
    onCommandAccepted: outbox.settle,
    onConversationsChanged: options.onConversationsChanged,
    onUnauthorized: options.onUnauthorized,
  });

  return {
    api: options.api,
    sync,
    outbox,
    reportUnauthorized: options.onUnauthorized,
    dispose: () => {
      sync.stop();
      outbox.dispose();
    },
  };
}
