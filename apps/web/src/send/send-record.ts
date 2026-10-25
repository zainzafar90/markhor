import { readOptionalFlag, readOptionalIds } from "../contract/attachment-contract.ts";
import { parseJsonText, readExact, readUuid } from "../contract/contract-reader.ts";

/* ids only: the bytes are already on the server */
export type SendRecord = {
  command_id: string;
  conversation_id: string;
  kind: "queue_next";
  text: string;
  model: string | null;
  attachments: string[];
  images_as_files: boolean;
};

export type StorageLike = Pick<Storage, "getItem" | "setItem" | "removeItem" | "key" | "length">;

export type StoredSend =
  | { kind: "valid"; storageKey: string; environmentId: string; record: SendRecord }
  | { kind: "broken"; storageKey: string; raw: string; reason: string };

const PREFIX = "zenro.send.v1:";

export function sendStorageKey(environmentId: string, commandId: string): string {
  return `${PREFIX}${environmentId}:${commandId}`;
}

/* records saved before attachments lack the two fields */
function readRecord(value: unknown): SendRecord {
  const record = readExact(
    value,
    "send",
    ["command_id", "conversation_id", "kind", "text", "model"],
    ["attachments", "images_as_files"],
  );

  return {
    command_id: readUuid(record, "command_id"),
    conversation_id: readUuid(record, "conversation_id"),
    kind: record.oneOf("kind", ["queue_next"] as const),
    text: record.str("text"),
    model: record.nullableStr("model"),
    attachments: readOptionalIds(record, "attachments"),
    images_as_files: readOptionalFlag(record, "images_as_files"),
  };
}

function parseStored(storageKey: string, raw: string): StoredSend {
  const [environmentId = "", commandId = ""] = storageKey.slice(PREFIX.length).split(":");
  const parsed = parseJsonText(readRecord, raw);

  if (!parsed.ok) {
    return { kind: "broken", storageKey, raw, reason: parsed.error };
  }

  if (parsed.value.command_id !== commandId || environmentId === "") {
    return { kind: "broken", storageKey, raw, reason: "storage key does not match the record" };
  }

  return { kind: "valid", storageKey, environmentId, record: parsed.value };
}

export function listStoredSends(storage: StorageLike): StoredSend[] {
  const keys: string[] = [];

  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);

    if (key?.startsWith(PREFIX)) {
      keys.push(key);
    }
  }

  return keys.map((key) => parseStored(key, storage.getItem(key) ?? ""));
}

/* throws when storage is full or blocked */
export function saveSendRecord(
  storage: StorageLike,
  environmentId: string,
  record: SendRecord,
): string {
  const key = sendStorageKey(environmentId, record.command_id);

  storage.setItem(key, JSON.stringify(record));

  return key;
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
