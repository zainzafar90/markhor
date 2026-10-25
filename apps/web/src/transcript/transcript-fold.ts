import type { Block, BlockBody } from "../contract/block-contract.ts";
import { runStatusBlockId, toolBlockId, userBlockId } from "../contract/block-ids.ts";
import type { CommandStatus } from "../contract/command-contract.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";
import { foldApprovalRequested, foldApprovalResolved } from "./transcript-fold-approval.ts";
import { foldAccepted } from "./transcript-fold-command.ts";
import { foldCompacted } from "./transcript-fold-compaction.ts";
import { foldQueueEdit } from "./transcript-fold-queue.ts";
import { foldQuestionAnswered, foldQuestionAsked } from "./transcript-fold-question.ts";

export type FoldLookup = {
  get(blockId: string): Block | undefined;
  nextOrdinal(): number;
};

function userBlock(
  lookup: FoldLookup,
  commandId: string | null,
): Array<Extract<Block, { kind: "user_text" }>> {
  const block = commandId === null ? undefined : lookup.get(userBlockId(commandId));

  return block?.kind === "user_text" ? [block] : [];
}

function withStatus(lookup: FoldLookup, commandId: string | null, status: CommandStatus): Block[] {
  return userBlock(lookup, commandId)
    .filter((block) => block.status !== status)
    .map((block) => ({ ...block, status }));
}

/* the server moves it to the end too */
function startedUserBlock(lookup: FoldLookup, commandId: string | null): Block[] {
  return userBlock(lookup, commandId).map((block) => ({
    ...block,
    status: "running",
    ordinal: lookup.nextOrdinal(),
  }));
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
    input_blob_id: null,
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

export function foldEvent(event: ZenroEvent, lookup: FoldLookup): Block[] {
  switch (event.type) {
    case "command.accepted": {
      return foldAccepted(event, lookup);
    }
    case "command.edited":
    case "queue.reordered": {
      return foldQueueEdit(event, lookup);
    }
    case "command.resolved": {
      const status = event.data.action === "cancel" ? "cancelled" : "completed";
      return withStatus(lookup, event.command_id, status);
    }
    case "run.started": {
      return startedUserBlock(lookup, event.command_id);
    }
    case "run.dispatch_unknown": {
      return withStatus(lookup, event.command_id, "dispatch_unknown");
    }
    case "run.text":
    case "run.reasoning": {
      return foldDelta(event, lookup);
    }
    case "run.tool_call": {
      return foldToolCall(event, lookup);
    }
    case "run.tool_result": {
      return foldToolResult(event, lookup);
    }
    case "run.ended": {
      return foldEnded(event, lookup);
    }
    case "run.approval_requested": {
      return foldApprovalRequested(event, lookup);
    }
    case "run.approval_resolved": {
      return foldApprovalResolved(event, lookup);
    }
    case "run.question_asked": {
      return foldQuestionAsked(event, lookup);
    }
    case "run.question_answered": {
      return foldQuestionAnswered(event, lookup);
    }
    case "run.compacted": {
      return foldCompacted(event, lookup);
    }
    case "run.reconciled": {
      return userBlock(lookup, event.command_id).map((block) => ({
        ...block,
        recovery: event.data,
      }));
    }
    case "conversation.created":
    case "conversation.titled":
    case "conversation.settings_changed":
    case "conversation.marked":
    case "queue.paused":
    case "queue.resumed":
    case "run.usage":
    case "run.context":
    case "usage.limits_observed":
    case "conversation.archived":
    case "conversation.unarchived":
    case "project.created":
    case "project.updated":
    case "project.removed":
    case "worktree.created":
    case "worktree.state_changed":
    case "worktree.published": {
      return [];
    }
  }
}
