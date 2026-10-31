import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import type { EnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { ConnectionState, StopStream, MarkhorApi } from "../api/markhor-api.ts";
import {
  createTranscriptStore,
  type TranscriptStore,
} from "../transcript/store/transcript-store.ts";
import type { SnapshotCache } from "./snapshot-cache.ts";
import { touchWarm } from "./warm-chats.ts";

export type SyncConnection = ConnectionState | "connecting";

export type SyncSnapshot = { connection: SyncConnection; environment: EnvironmentInfo | null };

export type SyncOptions = {
  api: MarkhorApi;
  onCommandAccepted(commandId: string): void;
  /* null after a reconnect, when anything may have changed */
  onConversationsChanged(event: MarkhorEvent | null): void;
  onUnauthorized(): void;
  snapshots?: SnapshotCache;
};

export type SyncSession = ReturnType<typeof createSyncSession>;

const DELTA_TYPES = new Set<MarkhorEvent["type"]>([
  "run.text",
  "run.reasoning",
  "run.usage",
  "run.tool_call",
  "run.tool_result",
]);

export function createSyncSession(options: SyncOptions) {
  const { api } = options;
  const stores = new Map<string, TranscriptStore>();
  let recent: string[] = [];
  let viewed: string | null = null;
  const listeners = new Set<() => void>();
  let snapshot: SyncSnapshot = { connection: "connecting", environment: null };
  let stopStream: StopStream | null = null;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;
  let epoch = 0;
  let attempt = 0;
  let closed = false;

  function setSnapshot(patch: Partial<SyncSnapshot>): void {
    snapshot = { ...snapshot, ...patch };
    listeners.forEach((listener) => listener());
  }

  function belongsToJournal(event: MarkhorEvent): boolean {
    const environment = snapshot.environment;

    return (
      environment !== null &&
      event.environment_id === environment.environment_id &&
      event.journal_generation === environment.journal_generation
    );
  }

  function onEvent(event: MarkhorEvent): void {
    if (!belongsToJournal(event)) {
      void connect();
      return;
    }

    if (event.conversation_id !== null) {
      stores.get(event.conversation_id)?.applyEvent(event);
    }

    if (event.type === "command.accepted") {
      options.onCommandAccepted(event.data.command_id);
    }

    if (!DELTA_TYPES.has(event.type)) {
      options.onConversationsChanged(event);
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

      setSnapshot({
        connection: globalThis.navigator?.onLine === false ? "offline" : "reconnecting",
      });
      retryTimer = setTimeout(() => void connect(), backoffDelayMs(attempt));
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
      batch,
      onResync: (reason) => {
        console.info("markhor: resync required", { reason });
        void connect();
      },
      onConnection: (connection) => setSnapshot({ connection }),
      onUnauthorized: options.onUnauthorized,
    });
  }

  /* the store, and its first load when it was cold */
  function warm(conversationId: string): [TranscriptStore, Promise<void>] {
    const touched = touchWarm(recent, conversationId, viewed);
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
      });
      stores.set(conversationId, store);
      loading = store.load();
    }

    return [store, loading];
  }

  return {
    connect,
    stop: halt,
    close(): void {
      closed = true;
      halt();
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
      viewed = conversationId;
      return warm(conversationId)[0];
    },
    preload: (conversationId: string): Promise<void> => warm(conversationId)[1],
    reload(conversationId: string): void {
      void stores.get(conversationId)?.load();
    },
    warmIds: (): readonly string[] => recent,
    peek: (conversationId: string): TranscriptStore | undefined => stores.get(conversationId),
  };
}
