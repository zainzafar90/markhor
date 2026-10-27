import type { RewindRequest } from "../contract/rewind-contract.ts";
import { keysWithPrefix } from "../send/keys-with-prefix.ts";
import type { StorageLike } from "../send/send-record.ts";
import {
  decodeRecord,
  encodeRecord,
  newRecord,
  type UnsentRecord,
} from "./resend-unsent-record.ts";

export type Unsent = UnsentRecord & { reason: string | null };

export type UnsentHold =
  | { kind: "held"; record: UnsentRecord }
  | { kind: "unsaved"; record: UnsentRecord; message: string };

/* the record a screen was showing: its send survives another tab's settlement */
export type Shown = { sendId: string; text: string | null };

const PREFIX = "zenro.resend-unsent:";
const LEGACY_ID = "legacy";

function keptSendId(
  earlier: UnsentRecord | null,
  shown: Shown | null,
  text: string,
): string | undefined {
  if (earlier !== null && (earlier.text === null || earlier.text === text)) {
    return earlier.sendId;
  }

  /* a null text was the rewind's own: whoever resolves it sends the same words */
  if (shown !== null && (shown.text === null || shown.text === text)) {
    return shown.sendId;
  }

  return undefined;
}

function keyOf(chat: string, id: string): string {
  return `${PREFIX}${chat}:${id}`;
}

export function createUnsentStore(storage: StorageLike) {
  const reasons = new Map<string, string>();
  const memory = new Map<string, string>();
  const listeners = new Map<string, Set<() => void>>();
  const cache = new Map<string, { sig: string; list: readonly Unsent[] }>();
  const legacySeen = new Map<string, UnsentRecord>();

  function rawAt(key: string): string | null {
    try {
      return storage.getItem(key) ?? memory.get(key) ?? null;
    } catch (failure) {
      console.error("zenro: could not read unsent text", failure);

      return memory.get(key) ?? null;
    }
  }

  /* an edit saved by an earlier version: kept, moved to its own record */
  function upgradeLegacy(chat: string): void {
    const legacyKey = PREFIX + chat;
    let raw: string | null = null;

    try {
      raw = storage.getItem(legacyKey);
    } catch {
      return;
    }

    if (raw === null) {
      return;
    }

    const record = legacySeen.get(raw) ?? {
      ...newRecord({ text: raw, rewind: null }),
      id: LEGACY_ID,
    };

    legacySeen.set(raw, record);

    try {
      if (storage.getItem(keyOf(chat, LEGACY_ID)) === null) {
        storage.setItem(keyOf(chat, LEGACY_ID), encodeRecord(record));
      }

      if (storage.getItem(legacyKey) === raw) {
        storage.removeItem(legacyKey);
      }
    } catch (failure) {
      console.error("zenro: could not upgrade unsent text", failure);
      memory.set(keyOf(chat, LEGACY_ID), encodeRecord(record));
    }
  }

  function keysOf(chat: string): string[] {
    const stored = keysWithPrefix(storage, `${PREFIX}${chat}:`);
    const held = [...memory.keys()].filter((key) => key.startsWith(`${PREFIX}${chat}:`));

    return [...new Set([...stored, ...held])].toSorted();
  }

  function list(chat: string): readonly Unsent[] {
    upgradeLegacy(chat);

    const found: Unsent[] = [];

    for (const key of keysOf(chat)) {
      const raw = rawAt(key);
      const record = raw === null ? null : decodeRecord(raw);

      if (record !== null) {
        found.push({ ...record, reason: reasons.get(key) ?? null });
      }
    }

    const sig = JSON.stringify(found);
    const hit = cache.get(chat);

    if (hit?.sig === sig) {
      return hit.list;
    }

    cache.set(chat, { sig, list: found });

    return found;
  }

  function notify(chat: string): void {
    for (const listener of listeners.get(chat) ?? []) {
      listener();
    }
  }

  function write(chat: string, record: UnsentRecord): UnsentHold {
    const key = keyOf(chat, record.id);

    reasons.delete(key);
    memory.delete(key);

    try {
      storage.setItem(key, encodeRecord(record));
    } catch (failure) {
      console.error("zenro: could not save unsent text", failure);
      memory.set(key, encodeRecord(record));
      notify(chat);

      return { kind: "unsaved", record, message: "This browser could not keep the text safe." };
    }

    notify(chat);

    return { kind: "held", record };
  }

  return {
    list,
    get: (chat: string, id: string): Unsent | null =>
      list(chat).find((each) => each.id === id) ?? null,
    /* a new operation: its own record, whatever else is stored */
    begin(chat: string, text: string | null, rewind: RewindRequest | null): UnsentHold {
      return write(chat, newRecord({ text, rewind }));
    },
    /* the rewind is done, or the text is the thing to send: same record, same send id */
    settle(chat: string, id: string, text: string, shown: Shown | null = null): UnsentHold {
      const earlier = list(chat).find((each) => each.id === id) ?? null;
      const sendId = keptSendId(earlier, shown, text);

      return write(chat, { ...newRecord({ text, rewind: null }, sendId), id: earlier?.id ?? id });
    },
    fail(chat: string, id: string, reason: string): void {
      reasons.set(keyOf(chat, id), reason);
      notify(chat);
    },
    remove(chat: string, id: string): void {
      const key = keyOf(chat, id);

      reasons.delete(key);
      memory.delete(key);

      try {
        storage.removeItem(key);
      } catch (failure) {
        console.error("zenro: could not clear unsent text", failure);
      }

      notify(chat);
    },
    subscribe(chat: string, listener: () => void): () => void {
      const set = listeners.get(chat) ?? new Set();

      set.add(listener);
      listeners.set(chat, set);

      return () => {
        set.delete(listener);
      };
    },
  };
}

export type UnsentStore = ReturnType<typeof createUnsentStore>;
