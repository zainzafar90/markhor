import { uuidV7 } from "../api/uuid-v7.ts";
import {
  readExact,
  readOptionalFlag,
  readOptionalUuid,
  readUuid,
} from "../contract/contract-reader.ts";
import { createKeyedRecords } from "../send/keyed-record-store.ts";
import { readOptionalIds } from "../contract/workspace/attachment-contract.ts";
import { readRewindRequest, type RewindRequest } from "../contract/transfer/rewind-contract.ts";

/* survives a crash between rewind and send */
export type UnsentRecord = {
  id: string;
  /* null: the rewind's own text, not read yet */
  text: string | null;
  /* one command id for every send attempt */
  sendId: string;
  /* set while the rewind may not have happened */
  rewind: RewindRequest | null;
  /* failed command this send retries */
  retryOf: string | null;
  /* file copies the send claims */
  attachments: string[];
  /* the original send's choice */
  imagesAsFiles: boolean;
};

export function newRecord(
  next: Pick<UnsentRecord, "text" | "rewind"> & {
    retryOf?: string | null;
    attachments?: readonly string[];
    imagesAsFiles?: boolean;
  },
  sendId: string = uuidV7(),
): UnsentRecord {
  return {
    text: next.text,
    rewind: next.rewind,
    retryOf: next.retryOf ?? null,
    attachments: [...(next.attachments ?? [])],
    imagesAsFiles: next.imagesAsFiles ?? false,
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
    ...(record.attachments.length > 0 && { attachments: record.attachments }),
    ...(record.imagesAsFiles && { images_as_files: true }),
  });
}

function readRecord(value: unknown): UnsentRecord {
  const record = readExact(
    value,
    "unsent_resend",
    ["id", "text", "send_id", "rewind"],
    ["retry_of", "attachments", "images_as_files"],
  );
  const rewind = record.raw("rewind");

  return {
    id: record.str("id"),
    text: record.nullableStr("text"),
    sendId: readUuid(record, "send_id"),
    rewind: rewind === null ? null : readRewindRequest(rewind),
    retryOf: readOptionalUuid(record, "retry_of"),
    attachments: readOptionalIds(record, "attachments"),
    imagesAsFiles: readOptionalFlag(record, "images_as_files"),
  };
}

export const UNSENT_PREFIX = "markhor.resend-unsent:";

/* foreign-shaped values are broken, not ours */
export const unsentRecords = createKeyedRecords<UnsentRecord>({
  prefix: UNSENT_PREFIX,
  read: readRecord,
  encode: encodeRecord,
  idOf: (record) => record.id,
});
