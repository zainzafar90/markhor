import {
  runStatusBlockId,
  toolBlockId,
  userBlockId,
  type Block,
  type BlockBody,
} from "../contract/block-contract.ts";
import type { CommandStatus } from "../contract/command-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";

export type FoldLookup = {
  get(blockId: string): Block | undefined;
  nextOrdinal(): number;
  textFor(commandId: string): string | null;
};

export type FoldResult = { blocks: Block[]; missingText: string | null };

const NO_CHANGE: FoldResult = { blocks: [], missingText: null };

function withStatus(lookup: FoldLookup, commandId: string | null, status: CommandStatus): Block[] {
  const block = commandId === null ? undefined : lookup.get(userBlockId(commandId));

  if (block?.kind !== "user_text" || block.status === status) {
    return [];
  }

  return [{ ...block, status }];
}

function created(event: ZenroEvent, lookup: FoldLookup, blockId: string, body: BlockBody): Block {
  return {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: event.run_id,
    ...body,
  };
}

function foldAccepted(
  event: Extract<ZenroEvent, { type: "command.accepted" }>,
  lookup: FoldLookup,
): FoldResult {
  const receipt = event.data;
  const blockId = userBlockId(receipt.command_id);

  if (receipt.kind !== "queue_next" || lookup.get(blockId)) {
    return NO_CHANGE;
  }

  const text = lookup.textFor(receipt.command_id);
  const block: Block = {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: receipt.command_id,
    run_id: null,
    kind: "user_text",
    text: text ?? "",
    status: "queued",
  };

  return { blocks: [block], missingText: text === null ? blockId : null };
}

function foldDelta(
  event: Extract<ZenroEvent, { type: "run.text" | "run.reasoning" }>,
  lookup: FoldLookup,
): Block[] {
  const existing = lookup.get(event.data.block_id);

  if (existing?.kind === "assistant_text" || existing?.kind === "reasoning") {
    return [{ ...existing, text: existing.text + event.data.text }];
  }

  const kind = event.type === "run.text" ? "assistant_text" : "reasoning";

  return [created(event, lookup, event.data.block_id, { kind, text: event.data.text })];
}

function foldToolResult(
  event: Extract<ZenroEvent, { type: "run.tool_result" }>,
  lookup: FoldLookup,
): Block[] {
  const blockId = toolBlockId(event.run_id ?? "", event.data.tool_id);
  const existing = lookup.get(blockId);
  const result = {
    is_error: event.data.is_error,
    output_preview: event.data.output_preview,
    blob_id: event.data.blob_id,
  };

  if (existing?.kind === "tool") {
    return [{ ...existing, ...result }];
  }

  const body: BlockBody = {
    kind: "tool",
    tool_id: event.data.tool_id,
    name: "",
    input_preview: "",
    ...result,
  };

  return [created(event, lookup, blockId, body)];
}

function foldToolCall(
  event: Extract<ZenroEvent, { type: "run.tool_call" }>,
  lookup: FoldLookup,
): Block[] {
  const blockId = toolBlockId(event.run_id ?? "", event.data.tool_id);
  const existing = lookup.get(blockId);

  if (existing?.kind === "tool") {
    return [{ ...existing, name: event.data.name, input_preview: event.data.input_preview }];
  }

  const body: BlockBody = {
    kind: "tool",
    ...event.data,
    is_error: null,
    output_preview: null,
    blob_id: null,
  };

  return [created(event, lookup, blockId, body)];
}

function foldEnded(event: Extract<ZenroEvent, { type: "run.ended" }>, lookup: FoldLookup): Block[] {
  const status = withStatus(lookup, event.command_id, event.data.status);
  const blockId = runStatusBlockId(event.run_id ?? "");

  if (lookup.get(blockId)) {
    return status;
  }

  return [...status, created(event, lookup, blockId, { kind: "run_status", ...event.data })];
}

/* mirrors the server's block folding, one event at a time */
export function foldEvent(event: ZenroEvent, lookup: FoldLookup): FoldResult {
  switch (event.type) {
    case "command.accepted": {
      return foldAccepted(event, lookup);
    }
    case "command.resolved": {
      const status = event.data.action === "cancel" ? "cancelled" : "completed";
      return { blocks: withStatus(lookup, event.command_id, status), missingText: null };
    }
    case "run.started": {
      return { blocks: withStatus(lookup, event.command_id, "running"), missingText: null };
    }
    case "run.dispatch_unknown": {
      return {
        blocks: withStatus(lookup, event.command_id, "dispatch_unknown"),
        missingText: null,
      };
    }
    case "run.text":
    case "run.reasoning": {
      return { blocks: foldDelta(event, lookup), missingText: null };
    }
    case "run.tool_call": {
      return { blocks: foldToolCall(event, lookup), missingText: null };
    }
    case "run.tool_result": {
      return { blocks: foldToolResult(event, lookup), missingText: null };
    }
    case "run.ended": {
      return { blocks: foldEnded(event, lookup), missingText: null };
    }
    case "conversation.created":
    case "queue.paused":
    case "queue.resumed":
    case "run.usage": {
      return NO_CHANGE;
    }
  }
}
