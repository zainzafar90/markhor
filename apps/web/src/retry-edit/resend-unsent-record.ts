import { uuidV7 } from "../api/uuid-v7.ts";
import { parseJsonText, readExact, readUuid } from "../contract/contract-reader.ts";
import { readRewindRequest, type RewindRequest } from "../contract/rewind-contract.ts";

/* what survives a crash between a rewind and its send; one record per operation */
export type UnsentRecord = {
  /* the record's own key: the rewind's command id, or the send id */
  id: string;
  /* null: the rewind's own text, not read yet */
  text: string | null;
  /* one command id for every send attempt of this text */
  sendId: string;
  /* set while the rewind may not have happened */
  rewind: RewindRequest | null;
};

export function newRecord(
  next: Pick<UnsentRecord, "text" | "rewind">,
  sendId: string = uuidV7(),
): UnsentRecord {
  return { ...next, sendId, id: next.rewind?.command_id ?? sendId };
}

export function encodeRecord(record: UnsentRecord): string {
  return JSON.stringify({
    id: record.id,
    text: record.text,
    send_id: record.sendId,
    rewind: record.rewind,
  });
}

function readRecord(value: unknown): UnsentRecord {
  const record = readExact(value, "unsent_resend", ["id", "text", "send_id", "rewind"]);
  const rewind = record.raw("rewind");

  return {
    id: record.str("id"),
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
