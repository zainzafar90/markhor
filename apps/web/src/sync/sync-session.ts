import type { ZenroEvent } from "../contract/event-contract.ts";
import type { EnvironmentInfo } from "../contract/reply-contract.ts";
import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { ConnectionState, StopStream, ZenroApi } from "../api/zenro-api.ts";
import { createTranscriptStore, type TranscriptStore } from "../transcript/transcript-store.ts";

export type SyncConnection = ConnectionState | "connecting";

export type SyncSnapshot = { connection: SyncConnection; environment: EnvironmentInfo | null };

export type SyncOptions = {
  api: ZenroApi;
  textFor(commandId: string): string | null;
  onCommandAccepted(commandId: string): void;
  onConversationsChanged(): void;
  onUnauthorized(): void;
};

export type SyncSession = ReturnType<typeof createSyncSession>;

const DELTA_TYPES = new Set<ZenroEvent["type"]>([
  "run.text",
  "run.reasoning",
  "run.usage",
  "run.tool_call",
  "run.tool_result",
]);

export function createSyncSession(options: SyncOptions) {
  const { api } = options;
  const stores = new Map<string, TranscriptStore>();
  const listeners = new Set<() => void>();
  let snapshot: SyncSnapshot = { connection: "connecting", environment: null };
  let stopStream: StopStream | null = null;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;
  let epoch = 0;
  let attempt = 0;

  function setSnapshot(patch: Partial<SyncSnapshot>): void {
    snapshot = { ...snapshot, ...patch };
    listeners.forEach((listener) => listener());
  }

  function belongsToJournal(event: ZenroEvent): boolean {
    const environment = snapshot.environment;

    return (
      environment !== null &&
      event.environment_id === environment.environment_id &&
      event.journal_generation === environment.journal_generation
    );
  }

  function onEvent(event: ZenroEvent): void {
    if (!belongsToJournal(event)) {
      void connect();
      return;
    }

    stores.get(event.conversation_id)?.applyEvent(event);

    if (event.type === "command.accepted") {
      options.onCommandAccepted(event.data.command_id);
    }

    if (!DELTA_TYPES.has(event.type)) {
      options.onConversationsChanged();
    }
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
    stores.forEach((store) => void store.load());
    options.onConversationsChanged();
    stopStream = api.streamEvents(result.value.seq, {
      onEvent,
      onResync: (reason) => {
        console.info("zenro: resync required", { reason });
        void connect();
      },
      onConnection: (connection) => setSnapshot({ connection }),
      onUnauthorized: options.onUnauthorized,
    });
  }

  return {
    connect,
    stop: halt,
    snapshot: () => snapshot,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    transcript(conversationId: string): TranscriptStore {
      const existing = stores.get(conversationId);

      if (existing) {
        return existing;
      }

      const store = createTranscriptStore(conversationId, {
        getBlocks: api.getBlocks,
        textFor: options.textFor,
        onUnauthorized: options.onUnauthorized,
      });

      stores.set(conversationId, store);
      void store.load();
      return store;
    },
  };
}
