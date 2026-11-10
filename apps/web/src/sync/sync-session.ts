import type { BlockPage } from "../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { MarkhorApi } from "../api/markhor-api.ts";
import type { ConnectionState, StopStream } from "../api/stream-state.ts";
import {
  createTranscriptStore,
  type TranscriptStore,
} from "../transcript/store/transcript-store.ts";
import type { SnapshotCache } from "./snapshot-cache.ts";
import { cloneProgress } from "../projects/clone/clone-progress.ts";
import { liveOutput } from "../transcript/tool/live-output.ts";
import { acpStatusMoved } from "./sync-acp-status.ts";
import { belongsToJournal, routeEvent, type EventHooks } from "./sync-event-route.ts";
import { touchWarm } from "./warm-chats.ts";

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
};

export type SyncSession = ReturnType<typeof createSyncSession>;

export function createSyncSession(options: SyncOptions) {
  const { api } = options;
  const stores = new Map<string, TranscriptStore>();
  let recent: string[] = [];
  const held = new Map<string, number>();
  const listeners = new Set<() => void>();
  let snapshot: SyncSnapshot = { connection: "connecting", retryAt: null, environment: null };
  let stopStream: StopStream | null = null;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;
  let epoch = 0;
  let attempt = 0;
  let closed = false;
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
    stopStream = api.streamEvents(result.value.seq, {
      onEvent,
      onToolOutput: (frame) => liveOutput.apply(frame),
      onCloneProgress: (frame) => cloneProgress.apply(frame),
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

  function warm(conversationId: string): [TranscriptStore, Promise<void>] {
    const touched = touchWarm(recent, conversationId, held);
    let store = stores.get(conversationId);
    let loading = Promise.resolve();

    recent = touched.recent;

    for (const evicted of touched.evicted) {
      stores.get(evicted)?.dispose();
      stores.delete(evicted);
    }

    if (!store) {
      store = createTranscriptStore(conversationId, {
        getBlocks: api.getBlocks,
        onUnauthorized: options.onUnauthorized,
        snapshots: options.snapshots,
        onNewestPage: options.onNewestPage,
      });
      stores.set(conversationId, store);
      loading = store.load();
    }

    return [store, loading];
  }

  return {
    connect,
    refreshEnvironment,
    stop: halt,
    close(): void {
      closed = true;
      halt();
      liveOutput.reset();
      stores.forEach((store) => store.dispose());
      stores.clear();
      recent = [];
    },
    snapshot: () => snapshot,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    /* opens a chat; loads it unless warm */
    view(conversationId: string): TranscriptStore {
      return warm(conversationId)[0];
    },
    /* mounted chats stay warm until released */
    hold(conversationId: string): () => void {
      held.set(conversationId, (held.get(conversationId) ?? 0) + 1);

      return () => {
        const count = (held.get(conversationId) ?? 1) - 1;

        if (count > 0) {
          held.set(conversationId, count);
        } else {
          held.delete(conversationId);
        }
      };
    },
    preload: (conversationId: string): Promise<void> => warm(conversationId)[1],
    reload(conversationId: string): void {
      void stores.get(conversationId)?.load();
    },
    warmIds: (): readonly string[] => recent,
    peek: (conversationId: string): TranscriptStore | undefined => stores.get(conversationId),
  };
}
