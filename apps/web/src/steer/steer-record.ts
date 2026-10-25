import { parseJsonText, readExact, readUuid } from "../contract/contract-reader.ts";
import type { StorageLike } from "../send/send-record.ts";

/* kept until the steer's outcome is known */
export type SteerRecord = {
  command_id: string;
  conversation_id: string;
  text: string;
  model: string | null;
  expected_run_id: string;
};

export type StoredSteer =
  | { kind: "valid"; key: string; record: SteerRecord }
  | { kind: "broken"; key: string; reason: string };

const PREFIX = "zenro.steer.v1:";

export function steerRecordKey(environmentId: string, commandId: string): string {
  return `${PREFIX}${environmentId}:${commandId}`;
}

function readRecord(value: unknown): SteerRecord {
  const record = readExact(value, "steer", [
    "command_id",
    "conversation_id",
    "text",
    "model",
    "expected_run_id",
  ]);

  return {
    command_id: readUuid(record, "command_id"),
    conversation_id: readUuid(record, "conversation_id"),
    text: record.str("text"),
    model: record.nullableStr("model"),
    expected_run_id: readUuid(record, "expected_run_id"),
  };
}

function parseStored(key: string, raw: string): StoredSteer {
  const parsed = parseJsonText(readRecord, raw);

  if (!parsed.ok) {
    return { kind: "broken", key, reason: parsed.error };
  }

  if (!key.endsWith(`:${parsed.value.command_id}`)) {
    return { kind: "broken", key, reason: "storage key does not match the record" };
  }

  return { kind: "valid", key, record: parsed.value };
}

function keysWith(storage: StorageLike, prefix: string): string[] {
  const keys: string[] = [];

  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);

    if (key?.startsWith(prefix)) {
      keys.push(key);
    }
  }

  return keys;
}

/* broken records block every chat: owner unknown */
export function findSteerRecord(
  storage: StorageLike,
  environmentId: string,
  conversationId: string,
): StoredSteer | null {
  const stored = keysWith(storage, `${PREFIX}${environmentId}:`).map((key) =>
    parseStored(key, storage.getItem(key) ?? ""),
  );
  const broken = stored.find((each) => each.kind === "broken");
  const mine = stored.find(
    (each) => each.kind === "valid" && each.record.conversation_id === conversationId,
  );

  return broken ?? mine ?? null;
}

/* throws when storage is full or blocked */
export function saveSteerRecord(
  storage: StorageLike,
  environmentId: string,
  record: SteerRecord,
): string {
  const key = steerRecordKey(environmentId, record.command_id);

  storage.setItem(key, JSON.stringify(record));

  return key;
}

/* exact keys only: other tabs keep theirs */
export function settleSteerRecord(storage: StorageLike, commandId: string): void {
  keysWith(storage, PREFIX)
    .filter((key) => key.endsWith(`:${commandId}`))
    .forEach((key) => storage.removeItem(key));
}
