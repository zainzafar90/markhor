import type { StorageLike } from "../send/send-record.ts";
import {
  encodeRecord,
  newRecord,
  UNSENT_PREFIX,
  type UnsentRecord,
} from "./resend-unsent-record.ts";

export const LEGACY_ID = "legacy";
export const LEGACY_PREFIX = UNSENT_PREFIX;

/* an edit saved by an earlier version: kept, moved to its own record */
export function upgradeLegacy(
  held: { storage: StorageLike; memory: Map<string, string>; seen: Map<string, UnsentRecord> },
  chat: string,
  recordKey: string,
): void {
  const legacyKey = LEGACY_PREFIX + chat;
  let raw: string | null = null;

  try {
    raw = held.storage.getItem(legacyKey);
  } catch {
    return;
  }

  if (raw === null) {
    return;
  }

  const record = held.seen.get(raw) ?? { ...newRecord({ text: raw, rewind: null }), id: LEGACY_ID };

  held.seen.set(raw, record);

  try {
    if (held.storage.getItem(recordKey) === null) {
      held.storage.setItem(recordKey, encodeRecord(record));
    }

    if (held.storage.getItem(legacyKey) === raw) {
      held.storage.removeItem(legacyKey);
    }
  } catch (failure) {
    console.error("zenro: could not upgrade unsent text", failure);
    held.memory.set(recordKey, encodeRecord(record));
  }
}
