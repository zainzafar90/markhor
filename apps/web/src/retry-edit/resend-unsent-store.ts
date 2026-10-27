import type { RewindRequest } from "../contract/rewind-contract.ts";
import type { SettingStorage } from "../settings/device-storage.ts";
import {
  decodeRecord,
  encodeRecord,
  legacyRecord,
  newRecord,
  type UnsentRecord,
} from "./resend-unsent-record.ts";

export type Unsent = UnsentRecord & { reason: string | null };

export type UnsentHold =
  | { kind: "held"; sendId: string }
  | { kind: "unsaved"; sendId: string; message: string };

const PREFIX = "zenro.resend-unsent:";

export function createUnsentStore(storage: SettingStorage) {
  const reasons = new Map<string, string>();
  const memory = new Map<string, string>();
  const cache = new Map<string, Unsent>();
  const listeners = new Map<string, Set<() => void>>();
  const legacy = new Map<string, { raw: string; record: UnsentRecord }>();

  /* an edit saved by an earlier version is kept, moved to the new format */
  function upgraded(conversationId: string, raw: string): UnsentRecord {
    const seen = legacy.get(conversationId);
    const record = seen?.raw === raw ? seen.record : legacyRecord(raw);

    legacy.set(conversationId, { raw, record });

    try {
      storage.setItem(PREFIX + conversationId, encodeRecord(record));
    } catch (failure) {
      console.error("zenro: could not upgrade unsent text", failure);
    }

    return record;
  }

  function stored(conversationId: string): UnsentRecord | null {
    let raw: string | null = null;

    try {
      raw = storage.getItem(PREFIX + conversationId);
    } catch (failure) {
      console.error("zenro: could not read unsent text", failure);
    }

    raw ??= memory.get(conversationId) ?? null;

    if (raw === null) {
      return null;
    }

    return decodeRecord(raw) ?? upgraded(conversationId, raw);
  }

  function read(conversationId: string): Unsent | null {
    const record = stored(conversationId);

    if (record === null) {
      cache.delete(conversationId);
      return null;
    }

    const reason = reasons.get(conversationId) ?? null;
    const hit = cache.get(conversationId);

    if (hit && sameRecord(hit, record) && hit.reason === reason) {
      return hit;
    }

    const next = { ...record, reason };

    cache.set(conversationId, next);
    return next;
  }

  function notify(conversationId: string): void {
    for (const listener of listeners.get(conversationId) ?? []) {
      listener();
    }
  }

  return {
    read,
    /* the same text keeps its send id: a second send is the same command */
    hold(
      conversationId: string,
      text: string | null,
      rewind: RewindRequest | null = null,
      /* the record a screen was showing: its send survives another tab's settlement */
      shown: { sendId: string; text: string | null } | null = null,
    ): UnsentHold {
      const earlier = stored(conversationId);
      const sendId = keptSendId(earlier, shown, text);
      const record = newRecord({ text, rewind }, sendId);

      reasons.delete(conversationId);
      memory.delete(conversationId);

      try {
        storage.setItem(PREFIX + conversationId, encodeRecord(record));
      } catch (failure) {
        console.error("zenro: could not save unsent text", failure);
        memory.set(conversationId, encodeRecord(record));
        notify(conversationId);

        return {
          kind: "unsaved",
          sendId: record.sendId,
          message: "This browser could not keep the text safe.",
        };
      }

      notify(conversationId);
      return { kind: "held", sendId: record.sendId };
    },
    fail(conversationId: string, reason: string): void {
      reasons.set(conversationId, reason);
      notify(conversationId);
    },
    clear(conversationId: string): void {
      reasons.delete(conversationId);
      memory.delete(conversationId);
      cache.delete(conversationId);

      try {
        storage.removeItem(PREFIX + conversationId);
      } catch (failure) {
        console.error("zenro: could not clear unsent text", failure);
      }

      notify(conversationId);
    },
    subscribe(conversationId: string, listener: () => void): () => void {
      const set = listeners.get(conversationId) ?? new Set();

      set.add(listener);
      listeners.set(conversationId, set);

      return () => {
        set.delete(listener);
      };
    },
  };
}

function keptSendId(
  earlier: UnsentRecord | null,
  shown: { sendId: string; text: string | null } | null,
  text: string | null,
): string | undefined {
  if (earlier?.text === text) {
    return earlier.sendId;
  }

  return shown?.text === text ? shown.sendId : undefined;
}

function sameRecord(a: UnsentRecord, b: UnsentRecord): boolean {
  return (
    a.text === b.text &&
    a.sendId === b.sendId &&
    JSON.stringify(a.rewind) === JSON.stringify(b.rewind)
  );
}

export type UnsentStore = ReturnType<typeof createUnsentStore>;
