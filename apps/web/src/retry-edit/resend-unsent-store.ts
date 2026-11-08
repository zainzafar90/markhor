import type { RewindRequest } from "../contract/transfer/rewind-contract.ts";
import type { StorageLike } from "../send/send-record.ts";
import { createSubscribers, type Subscribers } from "../state/store-subscribers.ts";
import { LEGACY_ID, upgradeLegacy } from "./resend-unsent-legacy.ts";
import {
  encodeRecord,
  newRecord,
  unsentRecords,
  type UnsentRecord,
} from "./resend-unsent-record.ts";

export type Unsent = UnsentRecord & { reason: string | null };

type UnsentHold =
  | { kind: "held"; record: UnsentRecord }
  | { kind: "unsaved"; record: UnsentRecord; message: string };

export type Shown = { sendId: string; text: string | null };

function keptSendId(
  earlier: UnsentRecord | null,
  shown: Shown | null,
  text: string,
): string | undefined {
  if (earlier !== null && (earlier.text === null || earlier.text === text)) {
    return earlier.sendId;
  }

  /* null text was rewind's own; resend same words */
  if (shown !== null && (shown.text === null || shown.text === text)) {
    return shown.sendId;
  }

  return undefined;
}

function keyOf(chat: string, id: string): string {
  return unsentRecords.key(chat, id);
}

/* durable false: storage blocked, memory only */
export function createUnsentStore(storage: StorageLike, durable: boolean = true) {
  const reasons = new Map<string, string>();
  const memory = new Map<string, string>();
  const channels = new Map<string, Subscribers>();
  const versions = new Map<string, number>();
  const cache = new Map<string, { version: number; list: readonly Unsent[] }>();
  const upgraded = new Set<string>();
  const legacySeen = new Map<string, UnsentRecord>();

  function rawAt(key: string): string | null {
    try {
      return storage.getItem(key) ?? memory.get(key) ?? null;
    } catch (failure) {
      console.error("markhor: could not read unsent text", failure);

      return memory.get(key) ?? null;
    }
  }

  function keysOf(chat: string): string[] {
    const stored = unsentRecords.keys(storage, chat);
    const held = [...memory.keys()].filter((key) => key.startsWith(keyOf(chat, "")));

    return [...new Set([...stored, ...held])].toSorted();
  }

  function versionOf(chat: string): number {
    return versions.get(chat) ?? 0;
  }

  function list(chat: string): readonly Unsent[] {
    if (!upgraded.has(chat)) {
      upgraded.add(chat);
      upgradeLegacy({ storage, memory, seen: legacySeen }, chat, keyOf(chat, LEGACY_ID));
      versions.set(chat, versionOf(chat) + 1);
    }

    const hit = cache.get(chat);

    if (hit?.version === versionOf(chat)) {
      return hit.list;
    }

    const found: Unsent[] = [];

    for (const key of keysOf(chat)) {
      const raw = rawAt(key);
      const decoded = raw === null ? null : unsentRecords.decode(key, raw);

      if (decoded?.kind === "valid") {
        found.push({ ...decoded.record, reason: reasons.get(key) ?? null });
      }
    }

    cache.set(chat, { version: versionOf(chat), list: found });

    return found;
  }

  function notify(chat: string): void {
    versions.set(chat, versionOf(chat) + 1);

    channels.get(chat)?.notify();
  }

  function write(chat: string, record: UnsentRecord): UnsentHold {
    const key = keyOf(chat, record.id);

    reasons.delete(key);
    memory.delete(key);

    const saved = unsentRecords.save(storage, key, record);

    if (saved.kind === "failed") {
      console.error("markhor: could not save unsent text", saved.error);
      memory.set(key, encodeRecord(record));
      notify(chat);

      return { kind: "unsaved", record, message: "This browser could not keep the text safe." };
    }

    notify(chat);

    return { kind: "held", record };
  }

  return {
    list,
    /* new operation gets its own record */
    begin(
      chat: string,
      text: string | null,
      rewind: RewindRequest | null,
      sendId?: string,
      retryOf?: string,
      attachments: readonly string[] = [],
      extras: { imagesAsFiles: boolean } = { imagesAsFiles: false },
    ): UnsentHold {
      const record = newRecord(
        { text, rewind, retryOf, attachments, imagesAsFiles: extras.imagesAsFiles },
        sendId,
      );

      /* intents dying with the page are no intent */
      if (!durable && rewind !== null) {
        return { kind: "unsaved", record, message: "This browser blocks storage." };
      }

      return write(chat, record);
    },
    /* same record and send id once rewind done */
    settle(chat: string, id: string, text: string, shown: Shown | null = null): UnsentHold {
      const earlier = list(chat).find((each) => each.id === id) ?? null;
      const sendId = keptSendId(earlier, shown, text);

      /* edited words are a new send */
      const retryOf = sendId === earlier?.sendId ? earlier?.retryOf : undefined;
      const kept = {
        text,
        rewind: null,
        retryOf,
        attachments: earlier?.attachments,
        imagesAsFiles: earlier?.imagesAsFiles,
      };

      return write(chat, { ...newRecord(kept, sendId), id: earlier?.id ?? id });
    },
    fail(chat: string, id: string, reason: string): void {
      reasons.set(keyOf(chat, id), reason);
      notify(chat);
    },
    remove(chat: string, id: string): void {
      const key = keyOf(chat, id);

      reasons.delete(key);
      memory.delete(key);

      const removed = unsentRecords.remove(storage, key);

      if (removed.kind === "failed") {
        console.error("markhor: could not clear unsent text", removed.error);
      }

      notify(chat);
    },
    /* another tab wrote storage: every chat reads again */
    refreshAll(): void {
      upgraded.clear();

      for (const chat of new Set([...cache.keys(), ...channels.keys()])) {
        notify(chat);
      }
    },
    subscribe(chat: string, listener: () => void): () => void {
      const channel = channels.get(chat) ?? createSubscribers();

      channels.set(chat, channel);

      return channel.subscribe(listener);
    },
  };
}

export type UnsentStore = ReturnType<typeof createUnsentStore>;
