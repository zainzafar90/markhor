import type { MarkhorApi } from "../api/markhor-api.ts";
import {
  createAttachmentStaging,
  type AttachmentStaging,
} from "../attachments/attachment-staging.ts";
import type { BlockPage } from "../contract/run/block-contract.ts";
import type { BackgroundTasksUpdate } from "../contract/background/background-tasks-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { Machine } from "../contract/transfer/transfer-machine-contract.ts";
import { createOutbox, type Outbox } from "../send/send-outbox.ts";
import type { OutboxClock } from "../send/send-clock.ts";
import type { StorageLike } from "../send/send-record.ts";
import { settleSteerRecord } from "../steer/steer-record.ts";
import { createChatPreloader, type ChatPreloader } from "../sync/chat-preload.ts";
import type { SnapshotCache } from "../sync/snapshot-cache.ts";
import { createSyncSession, type SyncSession } from "../sync/sync-session.ts";

/* current serves this page */
export type EnvironmentRef = {
  key: string;
  label: string;
  current: boolean;
  /* absent: direct pairing, which cannot move chats */
  machine?: Machine;
};

export type AppSession = {
  environment: EnvironmentRef;
  api: MarkhorApi;
  sync: SyncSession;
  outbox: Outbox;
  /* staged files per chat, per device */
  staging: AttachmentStaging;
  /* per-server browser storage: drafts and steers */
  storage: StorageLike;
  preloader: ChatPreloader;
  reportUnauthorized(): void;
  /* the network is back: resend and reconnect */
  wake(): void;
  /* foreground: replace a stream that may be dead */
  reconnect(): void;
  dispose(): void;
  /* terminal; dispose stays reusable */
  close(): Promise<void>;
};

type AppSessionOptions = {
  environment: EnvironmentRef;
  api: MarkhorApi;
  storage: StorageLike;
  clock: OutboxClock;
  onConversationsChanged(event: MarkhorEvent | null): void;
  onUnauthorized(): void;
  snapshots?: SnapshotCache;
  onNewestPage?(conversationId: string, page: BlockPage): void;
  onBackgroundTasks?(update: BackgroundTasksUpdate): void;
};

/* wires sends, transcripts and the event stream */
export function createAppSession(options: AppSessionOptions): AppSession {
  const staging = createAttachmentStaging({
    api: options.api,
    clock: options.clock,
    storage: options.storage,
    scope: options.environment.key,
    now: () => options.clock.now(),
  });
  const outbox = createOutbox({
    uploads: staging,
    api: options.api,
    storage: options.storage,
    clock: options.clock,
    onUnauthorized: options.onUnauthorized,
    onRefresh: (target, conversationId) => {
      if (target === "conversation") {
        sync.reload(conversationId);
      }

      if (target === "conversations") {
        options.onConversationsChanged(null);
      }
    },
  });

  const sync = createSyncSession({
    api: options.api,
    onCommandAccepted: (commandId) => {
      outbox.settle(commandId);
      settleSteerRecord(options.storage, commandId);
    },
    onConversationsChanged: options.onConversationsChanged,
    onUnauthorized: options.onUnauthorized,
    snapshots: options.snapshots,
    onNewestPage: options.onNewestPage,
    onBackgroundTasks: options.onBackgroundTasks,
  });

  const preloader = createChatPreloader({ load: sync.preload, clock: options.clock });
  let wasConnected = false;

  /* a reconnected stream proves the server reachable */
  sync.subscribe(() => {
    const connected = sync.snapshot().connection === "connected";

    if (connected && !wasConnected) {
      outbox.retryNow();
    }

    wasConnected = connected;
  });

  return {
    environment: options.environment,
    api: options.api,
    sync,
    outbox,
    staging,
    storage: options.storage,
    preloader,
    reportUnauthorized: options.onUnauthorized,
    wake: () => {
      outbox.retryNow();

      if (sync.snapshot().connection !== "connected") {
        void sync.connect();
      }
    },
    reconnect: () => {
      outbox.retryNow();
      void sync.connect();
    },
    dispose: () => {
      preloader.dispose();
      sync.stop();
      outbox.dispose();
      staging.dispose();
    },
    close: () => {
      preloader.dispose();
      sync.close();
      outbox.close();
      staging.dispose();

      return options.snapshots?.close() ?? Promise.resolve();
    },
  };
}
