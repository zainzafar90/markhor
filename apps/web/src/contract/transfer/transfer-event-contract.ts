import { readAttachmentRef, type AttachmentRef } from "../workspace/attachment-contract.ts";
import { fail, readExact, readUuid } from "../contract-reader.ts";
import { readPendingSwitch, type PendingSwitch } from "./handoff-contract.ts";

export type MovedIn = {
  transfer_id: string;
  source_name: string;
  source_conversation_id: string;
  pending: PendingSwitch;
  blocks: number;
};

export type MovedBlock = {
  source_block_id: string;
  kind: string;
  text: string | null;
  tool_id: string | null;
  name: string | null;
  input_preview: string | null;
  is_error: boolean | null;
  output_preview: string | null;
  run_status: string | null;
  error: string | null;
  end_reason: string | null;
  attachments: AttachmentRef[] | null;
};

export type MovedBlocks = { first: number; blocks: MovedBlock[] };

export type MovedOut = {
  transfer_id: string;
  target_name: string;
  target_conversation_id: string;
};

export type TransferEventBody =
  | { type: "conversation.moved_in"; data: MovedIn }
  | { type: "conversation.blocks_moved"; data: MovedBlocks }
  | { type: "conversation.moved_out"; data: MovedOut };

const TRANSFER_EVENT_TYPES = [
  "conversation.moved_in",
  "conversation.blocks_moved",
  "conversation.moved_out",
] as const satisfies readonly TransferEventBody["type"][];

export function transferEventType(type: string): TransferEventBody["type"] | undefined {
  return TRANSFER_EVENT_TYPES.find((candidate) => candidate === type);
}

function readMovedBlock(value: unknown, path: string): MovedBlock {
  const block = readExact(value, path, [
    "source_block_id",
    "kind",
    "text",
    "tool_id",
    "name",
    "input_preview",
    "is_error",
    "output_preview",
    "run_status",
    "error",
    "end_reason",
    "attachments",
  ]);

  return {
    source_block_id: block.str("source_block_id"),
    kind: block.str("kind"),
    text: block.nullableStr("text"),
    tool_id: block.nullableStr("tool_id"),
    name: block.nullableStr("name"),
    input_preview: block.nullableStr("input_preview"),
    is_error: block.nullableBool("is_error"),
    output_preview: block.nullableStr("output_preview"),
    run_status: block.nullableStr("run_status"),
    error: block.nullableStr("error"),
    end_reason: block.nullableStr("end_reason"),
    attachments:
      block.raw("attachments") === null
        ? null
        : block
            .list("attachments")
            .map((item, index) => readAttachmentRef(item, `${path}.attachments[${index}]`)),
  };
}

function readMovedIn(value: unknown, path: string): MovedIn {
  const moved = readExact(value, path, [
    "transfer_id",
    "source_name",
    "source_conversation_id",
    "pending",
    "blocks",
  ]);

  return {
    transfer_id: readUuid(moved, "transfer_id"),
    source_name: moved.str("source_name"),
    source_conversation_id: readUuid(moved, "source_conversation_id"),
    pending: readPendingSwitch(moved.raw("pending"), `${path}.pending`),
    blocks: moved.uint("blocks"),
  };
}

function readMovedBlocks(value: unknown, path: string): MovedBlocks {
  const page = readExact(value, path, ["first", "blocks"]);

  return {
    first: page.uint("first"),
    blocks: page
      .list("blocks")
      .map((item, index) => readMovedBlock(item, `${path}.blocks[${index}]`)),
  };
}

function readMovedOut(value: unknown, path: string): MovedOut {
  const moved = readExact(value, path, ["transfer_id", "target_name", "target_conversation_id"]);

  return {
    transfer_id: readUuid(moved, "transfer_id"),
    target_name: moved.str("target_name"),
    target_conversation_id: readUuid(moved, "target_conversation_id"),
  };
}

export function readTransferEvent(
  type: TransferEventBody["type"],
  value: unknown,
  path: string,
): TransferEventBody {
  switch (type) {
    case "conversation.moved_in": {
      return { type, data: readMovedIn(value, path) };
    }
    case "conversation.blocks_moved": {
      return { type, data: readMovedBlocks(value, path) };
    }
    case "conversation.moved_out": {
      return { type, data: readMovedOut(value, path) };
    }
    default: {
      return fail(path, `unknown transfer event "${type}"`);
    }
  }
}
