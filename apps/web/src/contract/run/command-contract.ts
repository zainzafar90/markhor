import {
  readOptionalFlag,
  readOptionalIds,
  readOptionalRefs,
  type AttachmentRef,
} from "../workspace/attachment-contract.ts";
import { readExact, readNullableUuid, readOptionalUuid, readUuid } from "../contract-reader.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

export const COMMAND_KINDS = ["queue_next", "interrupt", "steer"] as const;

export type CommandKind = (typeof COMMAND_KINDS)[number];

export const COMMAND_STATUSES = [
  "queued",
  "dispatching",
  "running",
  "completed",
  "failed",
  "interrupted",
  "dispatch_unknown",
  "cancelled",
  "steering",
  "delivered",
] as const;

export type CommandStatus = (typeof COMMAND_STATUSES)[number];

export type SubmitCommand = {
  command_id: string;
  kind: CommandKind;
  text: string;
  settings: { model: string | null };
  expected_run_id: string | null;
  expected_environment_id: string | null;
  /* omitted when empty or false */
  attachments?: string[];
  images_as_files?: boolean;
  skip_idle_compaction?: boolean;
  retry_of?: string;
};

type SettingsSnapshot = { harness: Harness; model: string; cwd: string };

export type Receipt = {
  command_id: string;
  conversation_id: string;
  kind: CommandKind;
  fingerprint: string;
  queue_position: number;
  seq: number;
  revision: number;
  accepted_at: string;
  settings_snapshot: SettingsSnapshot;
};

const RECEIPT_KEYS = [
  "command_id",
  "conversation_id",
  "kind",
  "fingerprint",
  "queue_position",
  "seq",
  "revision",
  "accepted_at",
  "settings_snapshot",
] as const;

function readSettings(value: unknown, path: string): { model: string | null } {
  return { model: readExact(value, path, ["model"]).nullableStr("model") };
}

export function readSubmitCommand(value: unknown): SubmitCommand {
  const body = readExact(
    value,
    "command",
    ["command_id", "kind", "text", "settings", "expected_run_id", "expected_environment_id"],
    ["attachments", "images_as_files", "skip_idle_compaction", "retry_of"],
  );
  const retryOf = readOptionalUuid(body, "retry_of");
  const attachments = readOptionalIds(body, "attachments");
  const imagesAsFiles = readOptionalFlag(body, "images_as_files");
  const skipIdle = readOptionalFlag(body, "skip_idle_compaction");

  return {
    command_id: readUuid(body, "command_id"),
    kind: body.oneOf("kind", COMMAND_KINDS),
    text: body.str("text"),
    settings: readSettings(body.raw("settings"), "command.settings"),
    expected_run_id: readNullableUuid(body, "expected_run_id"),
    expected_environment_id: readNullableUuid(body, "expected_environment_id"),
    ...(attachments.length > 0 && { attachments }),
    ...(imagesAsFiles && { images_as_files: true }),
    ...(skipIdle && { skip_idle_compaction: true }),
    ...(retryOf !== null && { retry_of: retryOf }),
  };
}

function readSnapshot(value: unknown, path: string): SettingsSnapshot {
  const snapshot = readExact(value, path, ["harness", "model", "cwd"]);

  return {
    harness: snapshot.oneOf("harness", HARNESSES),
    model: snapshot.str("model"),
    cwd: snapshot.str("cwd"),
  };
}

export function readReceipt(value: unknown, path: string): Receipt {
  const receipt = readExact(value, path, RECEIPT_KEYS);

  return {
    command_id: readUuid(receipt, "command_id"),
    conversation_id: readUuid(receipt, "conversation_id"),
    kind: receipt.oneOf("kind", COMMAND_KINDS),
    fingerprint: receipt.str("fingerprint"),
    queue_position: receipt.uint("queue_position"),
    seq: receipt.uint("seq"),
    revision: receipt.uint("revision"),
    accepted_at: receipt.str("accepted_at"),
    settings_snapshot: readSnapshot(receipt.raw("settings_snapshot"), `${path}.settings_snapshot`),
  };
}

export type AcceptedCommand = Receipt & { text: string; attachments?: AttachmentRef[] };

export function readAcceptedCommand(value: unknown, path: string): AcceptedCommand {
  const accepted = readExact(value, path, [...RECEIPT_KEYS, "text"], ["attachments"]);
  const receiptOnly = Object.fromEntries(RECEIPT_KEYS.map((key) => [key, accepted.raw(key)]));

  const attachments = readOptionalRefs(accepted, "attachments");

  return {
    ...readReceipt(receiptOnly, path),
    text: accepted.str("text"),
    ...(attachments.length > 0 && { attachments }),
  };
}
