import { uuidV7 } from "../api/uuid-v7.ts";
import { readExact, readOptionalUuid, readUuid } from "../contract/contract-reader.ts";
import { createKeyedRecords } from "../send/keyed-record-store.ts";
import { readRewindRequest, type RewindRequest } from "../contract/transfer/rewind-contract.ts";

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
  /* failed command this send retries */
  retryOf: string | null;
};

export function newRecord(
  next: Pick<UnsentRecord, "text" | "rewind"> & { retryOf?: string | null },
  sendId: string = uuidV7(),
): UnsentRecord {
  return {
    text: next.text,
    rewind: next.rewind,
    retryOf: next.retryOf ?? null,
    sendId,
    id: next.rewind?.command_id ?? sendId,
  };
}

export function encodeRecord(record: UnsentRecord): string {
  return JSON.stringify({
    id: record.id,
    text: record.text,
    send_id: record.sendId,
    rewind: record.rewind,
    retry_of: record.retryOf,
  });
}

function readRecord(value: unknown): UnsentRecord {
  const record = readExact(
    value,
    "unsent_resend",
    ["id", "text", "send_id", "rewind"],
    ["retry_of"],
  );
  const rewind = record.raw("rewind");

  return {
    id: record.str("id"),
    text: record.nullableStr("text"),
    sendId: readUuid(record, "send_id"),
    rewind: rewind === null ? null : readRewindRequest(rewind),
    retryOf: readOptionalUuid(record, "retry_of"),
  };
}

export const UNSENT_PREFIX = "markhor.resend-unsent:";

/* one record per key; a value in another shape is broken, not ours */
export const unsentRecords = createKeyedRecords<UnsentRecord>({
  prefix: UNSENT_PREFIX,
  read: readRecord,
  encode: encodeRecord,
  idOf: (record) => record.id,
});
