import { readOptionalFlag, readOptionalIds } from "../contract/workspace/attachment-contract.ts";
import { readExact, readOptionalUuid, readUuid } from "../contract/contract-reader.ts";
import { createKeyedRecords, keyOrThrow } from "./keyed-record-store.ts";

/* ids only; bytes are already on server */
export type SendRecord = {
  command_id: string;
  conversation_id: string;
  kind: "queue_next";
  text: string;
  model: string | null;
  attachments: string[];
  images_as_files: boolean;
  skip_idle_compaction?: boolean;
  retry_of?: string;
};

export type StorageLike = Pick<Storage, "getItem" | "setItem" | "removeItem" | "key" | "length">;

type StoredSend =
  | { kind: "valid"; storageKey: string; environmentId: string; record: SendRecord }
  | { kind: "broken"; storageKey: string; raw: string; reason: string };

const PREFIX = "markhor.send.v1:";

export function sendStorageKey(environmentId: string, commandId: string): string {
  return sends.key(environmentId, commandId);
}

/* records saved before attachments lack the two fields */
function readRecord(value: unknown): SendRecord {
  const record = readExact(
    value,
    "send",
    ["command_id", "conversation_id", "kind", "text", "model"],
    ["attachments", "images_as_files", "skip_idle_compaction", "retry_of"],
  );
  const retryOf = readOptionalUuid(record, "retry_of");

  return {
    command_id: readUuid(record, "command_id"),
    conversation_id: readUuid(record, "conversation_id"),
    kind: record.oneOf("kind", ["queue_next"] as const),
    text: record.str("text"),
    model: record.nullableStr("model"),
    attachments: readOptionalIds(record, "attachments"),
    images_as_files: readOptionalFlag(record, "images_as_files"),
    ...(readOptionalFlag(record, "skip_idle_compaction") && { skip_idle_compaction: true }),
    ...(retryOf !== null && { retry_of: retryOf }),
  };
}

const sends = createKeyedRecords<SendRecord>({
  prefix: PREFIX,
  read: readRecord,
  idOf: (record) => record.command_id,
});

function environmentOf(key: string): string {
  return key.slice(PREFIX.length).split(":")[0] ?? "";
}

export function listStoredSends(storage: StorageLike): StoredSend[] {
  return sends.list(storage).map((each) => {
    if (each.kind === "broken") {
      return { kind: "broken", storageKey: each.key, raw: each.raw, reason: each.reason };
    }

    return {
      kind: "valid",
      storageKey: each.key,
      environmentId: environmentOf(each.key),
      record: each.record,
    };
  });
}

/* throws when storage is full or blocked */
export function saveSendRecord(
  storage: StorageLike,
  environmentId: string,
  record: SendRecord,
): string {
  return keyOrThrow(sends.save(storage, sendStorageKey(environmentId, record.command_id), record));
}

/* used by mock mode and tests */
export function memoryStorage(): StorageLike & { items: Map<string, string> } {
  const items = new Map<string, string>();

  return {
    items,
    get length() {
      return items.size;
    },
    key: (index) => [...items.keys()][index] ?? null,
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => {
      items.set(key, value);
    },
    removeItem: (key) => {
      items.delete(key);
    },
  };
}
