import { uuidV7 } from "../api/uuid-v7.ts";
import { parseJsonText, readExact, readUuid } from "../contract/contract-reader.ts";
import { readRewindRequest, type RewindRequest } from "../contract/rewind-contract.ts";

/* what survives a crash between a rewind and its send */
export type UnsentRecord = {
  /* null: the rewind's own text, not read yet */
  text: string | null;
  /* one command id for every send attempt of this text */
  sendId: string;
  /* set while the rewind may not have happened */
  rewind: RewindRequest | null;
};

export type UnsentNext = Pick<UnsentRecord, "text" | "rewind">;

export function newRecord(next: UnsentNext, sendId: string = uuidV7()): UnsentRecord {
  return { ...next, sendId };
}

export function encodeRecord(record: UnsentRecord): string {
  return JSON.stringify({ text: record.text, send_id: record.sendId, rewind: record.rewind });
}

function readRecord(value: unknown): UnsentRecord {
  const record = readExact(value, "unsent_resend", ["text", "send_id", "rewind"]);
  const rewind = record.raw("rewind");

  return {
    text: record.nullableStr("text"),
    sendId: readUuid(record, "send_id"),
    rewind: rewind === null ? null : readRewindRequest(rewind),
  };
}

/* null: not this format */
export function decodeRecord(raw: string): UnsentRecord | null {
  const parsed = parseJsonText(readRecord, raw);

  return parsed.ok ? parsed.value : null;
}

/* before the send id, the stored value was the text itself */
export function legacyRecord(raw: string): UnsentRecord {
  return newRecord({ text: raw, rewind: null });
}
