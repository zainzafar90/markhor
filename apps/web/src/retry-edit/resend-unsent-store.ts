import type { RewindRequest } from "../contract/rewind-contract.ts";
import { keysWithPrefix } from "../send/keys-with-prefix.ts";
import type { StorageLike } from "../send/send-record.ts";
import { LEGACY_ID, upgradeLegacy } from "./resend-unsent-legacy.ts";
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

export type Shown = { sendId: string; text: string | null };

const PREFIX = "zenro.resend-unsent:";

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

/* durable: false when the browser blocks storage and only memory is left */
export function createUnsentStore(storage: StorageLike, durable: boolean = true) {
  const reasons = new Map<string, string>();
  const memory = new Map<string, string>();
  const listeners = new Map<string, Set<() => void>>();
  const versions = new Map<string, number>();
  const cache = new Map<string, { version: number; list: readonly Unsent[] }>();
  const upgraded = new Set<string>();
  const legacySeen = new Map<string, UnsentRecord>();

  function rawAt(key: string): string | null {
    try {
      return storage.getItem(key) ?? memory.get(key) ?? null;
    } catch (failure) {
      console.error("zenro: could not read unsent text", failure);

      return memory.get(key) ?? null;
    }
  }

  function keysOf(chat: string): string[] {
    const stored = keysWithPrefix(storage, `${PREFIX}${chat}:`);
    const held = [...memory.keys()].filter((key) => key.startsWith(`${PREFIX}${chat}:`));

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
      const record = raw === null ? null : decodeRecord(raw);

      if (record !== null) {
        found.push({ ...record, reason: reasons.get(key) ?? null });
      }
    }

    cache.set(chat, { version: versionOf(chat), list: found });

    return found;
  }

  function notify(chat: string): void {
    versions.set(chat, versionOf(chat) + 1);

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
    /* a new operation: its own record, whatever else is stored */
    begin(chat: string, text: string | null, rewind: RewindRequest | null): UnsentHold {
      const record = newRecord({ text, rewind });

      /* an intent that dies with the page is no intent */
      if (!durable && rewind !== null) {
        return { kind: "unsaved", record, message: "This browser blocks storage." };
      }

      return write(chat, record);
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
    /* another tab wrote storage: every chat reads again */
    refreshAll(): void {
      upgraded.clear();

      for (const chat of new Set([...cache.keys(), ...listeners.keys()])) {
        notify(chat);
      }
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
