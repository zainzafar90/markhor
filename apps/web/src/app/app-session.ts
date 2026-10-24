import type { ZenroApi } from "../api/zenro-api.ts";
import { createOutbox, type Outbox, type OutboxClock } from "../send/send-outbox.ts";
import type { StorageLike } from "../send/send-record.ts";
import { createChatPreloader, type ChatPreloader } from "../sync/chat-preload.ts";
import type { SnapshotCache } from "../sync/snapshot-cache.ts";
import { createSyncSession, type SyncSession } from "../sync/sync-session.ts";

export type AppSession = {
  api: ZenroApi;
  sync: SyncSession;
  outbox: Outbox;
  preloader: ChatPreloader;
  reportUnauthorized(): void;
  dispose(): void;
};

export type AppSessionOptions = {
  api: ZenroApi;
  storage: StorageLike;
  clock: OutboxClock;
  onConversationsChanged(): void;
  onUnauthorized(): void;
  snapshots?: SnapshotCache;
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
        sync.reload(conversationId);
      }

      if (target === "conversations") {
        options.onConversationsChanged();
      }
    },
  });

  const sync = createSyncSession({
    api: options.api,
    onCommandAccepted: outbox.settle,
    onConversationsChanged: options.onConversationsChanged,
    onUnauthorized: options.onUnauthorized,
    snapshots: options.snapshots,
  });

  const preloader = createChatPreloader({ load: sync.preload, clock: options.clock });

  return {
    api: options.api,
    sync,
    outbox,
    preloader,
    reportUnauthorized: options.onUnauthorized,
    dispose: () => {
      preloader.dispose();
      sync.stop();
      outbox.dispose();
    },
  };
}
