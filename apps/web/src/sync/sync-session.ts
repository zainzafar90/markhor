import type { BlockPage } from "../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { MarkhorApi } from "../api/markhor-api.ts";
import type { ConnectionState, StopStream } from "../api/stream-state.ts";
import type { BackgroundTasksUpdate } from "../contract/background/background-tasks-contract.ts";
import type { SnapshotCache } from "./snapshot-cache.ts";
import { cloneProgress } from "../projects/clone/clone-progress.ts";
import { liveOutput } from "../transcript/tool/live-output.ts";
import { acpStatusMoved } from "./sync-acp-status.ts";
import { belongsToJournal, routeEvent, type EventHooks } from "./sync-event-route.ts";
import { createChatStores } from "./stores/sync-chat-stores.ts";

export type SyncConnection = ConnectionState | "connecting";

/* retryAt: epoch ms of next attempt */
export type SyncSnapshot = {
  connection: SyncConnection;
  retryAt: number | null;
  environment: EnvironmentInfo | null;
};

type SyncOptions = EventHooks & {
  api: MarkhorApi;
  onUnauthorized(): void;
  snapshots?: SnapshotCache;
  onNewestPage?(conversationId: string, page: BlockPage): void;
  /* live only; never journaled */
  onBackgroundTasks?(update: BackgroundTasksUpdate): void;
};

export type SyncSession = ReturnType<typeof createSyncSession>;

export function createSyncSession(options: SyncOptions) {
  const { api } = options;
  const chats = createChatStores(options);
  const stores = chats.stores;
  const listeners = new Set<() => void>();
  let snapshot: SyncSnapshot = { connection: "connecting", retryAt: null, environment: null };
  let stopStream: StopStream | null = null;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;
  let epoch = 0;
  let attempt = 0;
  let closed = false;
  let lastActivityAt: number | null = null;
  const acpChats = new Set<string>();

  function setSnapshot(patch: Partial<SyncSnapshot>): void {
    snapshot = { ...snapshot, ...patch };
    listeners.forEach((listener) => listener());
  }

  /* same journal only */
  async function refreshEnvironment(): Promise<void> {
    const started = epoch;
    const result = await api.getEnvironment();
    const current = snapshot.environment;

    if (
      started === epoch &&
      result.kind === "ok" &&
      current !== null &&
      result.value.environment_id === current.environment_id &&
      result.value.journal_generation === current.journal_generation
    ) {
      setSnapshot({ environment: result.value });
    }
  }

  function onEvent(event: MarkhorEvent): void {
    if (!belongsToJournal(event, snapshot.environment)) {
      void connect();
      return;
    }

    routeEvent(event, stores, options);

    if (acpStatusMoved(event, acpChats)) {
      void refreshEnvironment();
    }
  }

  function batch<T>(apply: () => T): T {
    const open = [...stores.values()];
    const within = (index: number): T => {
      const store = open[index];

      return store === undefined ? apply() : store.blocks.batch(() => within(index + 1));
    };

    return within(0);
  }

  function halt(): void {
    epoch += 1;
    stopStream?.();
    stopStream = null;

    if (retryTimer !== null) {
      clearTimeout(retryTimer);
      retryTimer = null;
    }
  }

  async function connect(): Promise<void> {
    if (closed) {
      return;
    }

    halt();
    liveOutput.reset();
    lastActivityAt = null;

    const started = epoch;
    const result = await api.getEnvironment();

    if (started !== epoch) {
      return;
    }

    if (result.kind !== "ok") {
      if (result.kind === "rejected" && result.status === 401) {
        options.onUnauthorized();
        return;
      }

      const delay = backoffDelayMs(attempt);

      setSnapshot({
        connection: globalThis.navigator?.onLine === false ? "offline" : "reconnecting",
        retryAt: Date.now() + delay,
      });
      retryTimer = setTimeout(() => void connect(), delay);
      attempt += 1;
      return;
    }

    attempt = 0;
    setSnapshot({ environment: result.value });
    void options.snapshots?.retain(result.value.environment_id, result.value.journal_generation);
    stores.forEach((store) => void store.load());
    options.onConversationsChanged(null);
    lastActivityAt = Date.now();
    stopStream = api.streamEvents(result.value.seq, {
      onEvent,
      onActivity: () => {
        lastActivityAt = Date.now();
      },
      onToolOutput: (frame) => liveOutput.apply(frame),
      onCloneProgress: (frame) => cloneProgress.apply(frame),
      onBackgroundTasks: (update) => options.onBackgroundTasks?.(update),
      batch,
      onResync: (reason) => {
        console.info("markhor: resync required", { reason });
        void connect();
      },
      onConnection: (connection, retryInMs) =>
        setSnapshot({
          connection,
          retryAt: retryInMs === undefined ? null : Date.now() + retryInMs,
        }),
      onUnauthorized: options.onUnauthorized,
    });
  }

  return {
    connect,
    refreshEnvironment,
    stop: halt,
    /* null: no stream has delivered yet */
    idleMs: (): number | null => (lastActivityAt === null ? null : Date.now() - lastActivityAt),
    close(): void {
      closed = true;
      halt();
      liveOutput.reset();
      chats.dispose();
    },
    snapshot: () => snapshot,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    ...chats.api,
  };
}
