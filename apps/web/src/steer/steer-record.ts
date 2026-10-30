import { readExact, readUuid } from "../contract/contract-reader.ts";
import { createKeyedRecords, keyOrThrow, throwIfFailed } from "../send/keyed-record-store.ts";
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

const PREFIX = "markhor.steer.v1:";

export function steerRecordKey(environmentId: string, commandId: string): string {
  return steers.key(environmentId, commandId);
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

const steers = createKeyedRecords<SteerRecord>({
  prefix: PREFIX,
  read: readRecord,
  idOf: (record) => record.command_id,
});

/* broken records block every chat: owner unknown */
export function findSteerRecord(
  storage: StorageLike,
  environmentId: string,
  conversationId: string,
): StoredSteer | null {
  const stored = steers.list(storage, environmentId).map((each): StoredSteer => {
    return each.kind === "broken"
      ? { kind: "broken", key: each.key, reason: each.reason }
      : { kind: "valid", key: each.key, record: each.record };
  });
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
  return keyOrThrow(steers.save(storage, steerRecordKey(environmentId, record.command_id), record));
}

/* exact keys only: other tabs keep theirs */
export function settleSteerRecord(storage: StorageLike, commandId: string): void {
  for (const key of steers.keys(storage).filter((each) => each.endsWith(`:${commandId}`))) {
    throwIfFailed(steers.remove(storage, key));
  }
}
