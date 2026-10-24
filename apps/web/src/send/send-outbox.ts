import { uuidV7 } from "../api/uuid-v7.ts";
import type { ZenroApi } from "../api/zenro-api.ts";
import { decideSendReply, type RefreshTarget } from "./send-decision.ts";
import {
  interruptCommand,
  pendingSend,
  queueNextCommand,
  stateAfter,
  type OutboxEntry,
  type PendingSend,
} from "./send-entry.ts";
import { listStoredSends, saveSendRecord, type StorageLike } from "./send-record.ts";

export type OutboxClock = {
  now(): number;
  setTimeout(run: () => void, ms: number): unknown;
  clearTimeout(handle: unknown): void;
};

export type OutboxOptions = {
  api: Pick<ZenroApi, "submitCommand">;
  storage: StorageLike;
  clock: OutboxClock;
  onUnauthorized(): void;
  onRefresh(target: RefreshTarget, conversationId: string): void;
};

export type Outbox = ReturnType<typeof createOutbox>;

export function createOutbox(options: OutboxOptions) {
  const { api, storage, clock } = options;
  const entries = new Map<string, OutboxEntry>();
  const timers = new Map<string, unknown>();
  const listeners = new Set<() => void>();
  let snapshot: readonly OutboxEntry[] = [];

  function publish(): void {
    snapshot = [...entries.values()];
    listeners.forEach((listener) => listener());
  }

  function put(entry: OutboxEntry, key: string): void {
    entries.set(key, entry);
    publish();
  }

  function clearTimer(key: string): void {
    if (timers.has(key)) {
      clock.clearTimeout(timers.get(key));
      timers.delete(key);
    }
  }

  function discard(key: string): void {
    const entry = entries.get(key);

    if (!entry) {
      return;
    }

    clearTimer(key);

    if (entry.storageKey !== null) {
      storage.removeItem(entry.storageKey);
    }

    entries.delete(key);
    publish();
  }

  async function attempt(commandId: string, attemptIndex: number): Promise<void> {
    const entry = entries.get(commandId);

    if (entry?.kind !== "pending") {
      return;
    }

    put({ ...entry, state: { kind: "sending", attempt: attemptIndex } }, commandId);

    const result = await api.submitCommand(entry.conversationId, entry.command);
    const current = entries.get(commandId);

    /* settled by its event or discarded meanwhile */
    if (current?.kind !== "pending" || current.state.kind !== "sending") {
      return;
    }

    const decision = decideSendReply(result, attemptIndex, commandId);
    const finished = decision.kind === "accepted" || decision.kind === "rejected";

    if (finished && current.storageKey !== null) {
      storage.removeItem(current.storageKey);
    }

    put({ ...current, state: stateAfter(decision, attemptIndex, clock.now()) }, commandId);

    if (decision.kind === "retry") {
      const retry = (): void => {
        timers.delete(commandId);
        void attempt(commandId, attemptIndex + 1);
      };

      timers.set(commandId, clock.setTimeout(retry, decision.delayMs));
    }

    if (decision.kind === "rejected") {
      options.onRefresh(decision.refresh, current.conversationId);
    }

    if (decision.kind === "blocked" && decision.code === "unauthorized") {
      options.onUnauthorized();
    }
  }

  function enqueue(entry: PendingSend): PendingSend {
    put(entry, entry.command.command_id);
    void attempt(entry.command.command_id, 0);
    return entry;
  }

  /* saves the record before the first POST */
  function send(conversationId: string, text: string, environmentId: string): PendingSend {
    const commandId = uuidV7();
    const storageKey = saveSendRecord(storage, environmentId, {
      command_id: commandId,
      conversation_id: conversationId,
      kind: "queue_next",
      text,
      model: null,
    });
    const command = queueNextCommand(commandId, text, null, environmentId);

    return enqueue(pendingSend(conversationId, environmentId, storageKey, command));
  }

  return {
    send,
    discard,
    entries: () => snapshot,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    textFor(commandId: string): string | null {
      const entry = entries.get(commandId);
      return entry?.kind === "pending" ? entry.command.text : null;
    },
    /* the accepted event proves the server stored it */
    settle: discard,
    interrupt(conversationId: string, runId: string, environmentId: string): void {
      const command = interruptCommand(uuidV7(), runId, environmentId);

      enqueue(pendingSend(conversationId, environmentId, null, command));
    },
    sendAgain(key: string, environmentId: string): void {
      const entry = entries.get(key);

      if (entry?.kind === "pending") {
        discard(key);
        send(entry.conversationId, entry.command.text, environmentId);
      }
    },
    resumeUnauthorized(): void {
      for (const [key, entry] of entries) {
        if (
          entry.kind === "pending" &&
          entry.state.kind === "blocked" &&
          entry.state.code === "unauthorized"
        ) {
          void attempt(key, 0);
        }
      }
    },
    restore(): void {
      for (const stored of listStoredSends(storage)) {
        if (stored.kind === "broken") {
          put(stored, stored.storageKey);
        } else if (!entries.has(stored.record.command_id)) {
          const { record, environmentId, storageKey } = stored;
          const command = queueNextCommand(
            record.command_id,
            record.text,
            record.model,
            environmentId,
          );

          enqueue(pendingSend(record.conversation_id, environmentId, storageKey, command));
        }
      }
    },
    dispose(): void {
      [...timers.keys()].forEach(clearTimer);
    },
  };
}
