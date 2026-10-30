import type { StorageLike } from "../send/send-record.ts";
import {
  encodeRecord,
  newRecord,
  UNSENT_PREFIX,
  unsentRecords,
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

  const fresh = newRecord({ text: raw, rewind: null });
  let record = held.seen.get(raw) ?? { ...fresh, id: `legacy-${fresh.sendId}` };
  const legacyRecordKey = recordKey;

  recordKey = unsentRecords.key(chat, record.id);

  held.seen.set(raw, record);

  try {
    const earlier = held.storage.getItem(legacyRecordKey);
    const decoded = earlier === null ? null : unsentRecords.decode(legacyRecordKey, earlier);
    const migrated = unsentRecords
      .list(held.storage, chat)
      .find(
        (item) =>
          item.kind === "valid" &&
          item.record.id.startsWith("legacy-") &&
          item.record.text === raw &&
          item.record.rewind === null,
      );

    if (
      decoded?.kind === "valid" &&
      decoded.record.text === raw &&
      decoded.record.rewind === null
    ) {
      record = decoded.record;
      held.seen.set(raw, record);
    } else if (migrated?.kind === "valid") {
      record = migrated.record;
    }

    recordKey = unsentRecords.key(chat, record.id);
    held.seen.set(raw, record);
    held.storage.setItem(recordKey, encodeRecord(record));

    if (held.storage.getItem(legacyKey) === raw) {
      held.storage.removeItem(legacyKey);
    }
  } catch (failure) {
    console.error("markhor: could not upgrade unsent text", failure);
    held.memory.set(recordKey, encodeRecord(record));
  }
}
