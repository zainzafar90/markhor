import { uuidV7 } from "../api/uuid-v7.ts";
import { markChatSent } from "../conversations/empty-chat-record.ts";
import { createSubscribers } from "../state/store-subscribers.ts";
import { attemptSend, type OutboxOptions } from "./send-attempt.ts";
import {
  commandExtras,
  interruptCommand,
  NO_EXTRAS,
  NOT_SAVED,
  pendingSend,
  queueNextCommand,
  recordCommand,
  type OutboxEntry,
  type PendingSend,
  type SendAgainResult,
  type SendExtras,
} from "./send-entry.ts";
import { listStoredSends, saveSendRecord } from "./send-record.ts";
import { unauthorizedKeys, waitingRetries } from "./wake/send-wake.ts";

export type Outbox = ReturnType<typeof createOutbox>;

export function createOutbox(options: OutboxOptions) {
  const { storage, clock } = options;
  const entries = new Map<string, OutboxEntry>();
  const timers = new Map<string, unknown>();
  const subscribers = createSubscribers();
  let snapshot: readonly OutboxEntry[] = [];
  let closed = false;

  function publish(): void {
    snapshot = [...entries.values()];
    subscribers.notify();
  }

  function put(entry: OutboxEntry, key: string): void {
    if (closed) {
      return;
    }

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

  function attempt(commandId: string, attemptIndex: number): Promise<void> {
    return attemptSend({ ...options, entries, timers, put }, commandId, attemptIndex);
  }

  function enqueue(entry: PendingSend): PendingSend {
    put(entry, entry.command.command_id);
    void attempt(entry.command.command_id, 0);
    return entry;
  }

  /* saves the record before the first POST */
  /* model null: the chat's own model */
  function send(
    conversationId: string,
    text: string,
    environmentId: string,
    model: string | null = null,
    extras: SendExtras = NO_EXTRAS,
    commandId: string = uuidV7(),
  ): PendingSend {
    markChatSent(conversationId);

    if (closed) {
      return pendingSend(
        conversationId,
        environmentId,
        null,
        queueNextCommand(commandId, text, model, environmentId, extras),
      );
    }

    const queued = entries.get(commandId);

    /* a caller-chosen id in flight is not resent */
    if (queued?.kind === "pending") {
      return queued;
    }

    const storageKey = saveSendRecord(storage, environmentId, {
      command_id: commandId,
      conversation_id: conversationId,
      kind: "queue_next",
      text,
      model,
      ...extras,
    });
    const command = queueNextCommand(commandId, text, model, environmentId, extras);

    return enqueue(pendingSend(conversationId, environmentId, storageKey, command));
  }

  return {
    send,
    discard,
    entries: () => snapshot,
    subscribe: subscribers.subscribe,
    /* the accepted event proves the server stored it */
    settle: discard,
    interrupt(conversationId: string, runId: string, environmentId: string): void {
      if (closed) {
        return;
      }

      const command = interruptCommand(uuidV7(), runId, environmentId);

      enqueue(pendingSend(conversationId, environmentId, null, command));
    },
    /* the replacement is saved before the original goes */
    sendAgain(key: string, environmentId: string): SendAgainResult {
      const entry = entries.get(key);

      if (entry?.kind !== "pending") {
        return { kind: "failed", message: "That message is already gone." };
      }

      const { command } = entry;

      try {
        send(entry.conversationId, command.text, environmentId, command.settings.model, {
          ...commandExtras(command),
        });
      } catch (failure) {
        console.error("markhor: could not save the replacement send", failure);

        return { kind: "failed", message: NOT_SAVED };
      }

      discard(key);

      return { kind: "sent" };
    },
    resumeUnauthorized(): void {
      unauthorizedKeys(entries).forEach((key) => void attempt(key, 0));
    },
    retryNow(): void {
      for (const { key, next } of waitingRetries(entries, timers)) {
        clearTimer(key);
        void attempt(key, next);
      }
    },
    restore(): void {
      for (const stored of listStoredSends(storage)) {
        if (stored.kind === "broken") {
          put(stored, stored.storageKey);
        } else if (!entries.has(stored.record.command_id)) {
          const { record, environmentId, storageKey } = stored;

          enqueue(
            pendingSend(
              record.conversation_id,
              environmentId,
              storageKey,
              recordCommand(record, environmentId),
            ),
          );
        }
      }
    },
    dispose(): void {
      [...timers.keys()].forEach(clearTimer);
    },
    /* late replies then find no entry */
    close(): void {
      closed = true;
      [...timers.keys()].forEach(clearTimer);
      entries.clear();
      snapshot = [];
      subscribers.notify();
    },
  };
}
