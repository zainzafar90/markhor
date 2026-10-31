import type { Block } from "../contract/run/block-contract.ts";
import { userBlockId } from "../contract/run/block-ids.ts";
import type { PendingSwitch } from "../contract/transfer/handoff-contract.ts";
import type { ChatMove } from "../contract/transfer/transfer-link-contract.ts";
import type { MovedBlock } from "../contract/transfer/transfer-event-contract.ts";
import { upsertBlocks } from "./mock-block-order.ts";
import { createMockConversation } from "./mock-conversation-create.ts";
import { emit, nowIso, type MockConversation } from "./mock-journal.ts";
import { folderFacts } from "./mock-transfer-facts.ts";
import type { MockTransfer } from "./mock-transfer-hub.ts";
import { gitExtra } from "./workspace/mock-git-status.ts";
import type { FoundEnds } from "./mock-transfer-preview.ts";

const HISTORY_KINDS: ReadonlySet<Block["kind"]> = new Set([
  "user_text",
  "assistant_text",
  "reasoning",
  "tool",
  "notice",
  "run_status",
]);

export type CommitResult = { kind: "committed" } | { kind: "failed"; reason: string };

/* read-only history: no command, run or blob links back */
function historyCopies(chat: MockConversation, copyId: string): Block[] {
  return chat.blocks
    .filter((block) => block.rewound === undefined && HISTORY_KINDS.has(block.kind))
    .filter((block) => !(block.kind === "user_text" && block.status === "queued"))
    .map((block, index) => ({
      ...block,
      block_id: `mv:${copyId}:${index + 1}`,
      ordinal: index + 1,
      command_id: null,
      run_id: null,
    }));
}

function movedBlock(block: Block): MovedBlock {
  const text =
    block.kind === "user_text" || block.kind === "assistant_text" || block.kind === "reasoning"
      ? block.text
      : null;
  const tool = block.kind === "tool" ? block : null;

  return {
    source_block_id: block.block_id,
    kind: block.kind,
    text,
    tool_id: tool?.tool_id ?? null,
    name: tool?.name ?? null,
    input_preview: tool?.input_preview ?? null,
    is_error: tool?.is_error ?? null,
    output_preview: tool?.output_preview ?? null,
    run_status: block.kind === "run_status" ? block.status : null,
    error: null,
    end_reason: null,
    attachments: null,
  };
}

/* queued messages arrive in order, paused */
function carryQueue(ends: FoundEnds, moved: MockConversation, first: number): Block[] {
  const { chat, source, target } = ends;
  const blocks: Block[] = [];

  for (const commandId of chat.queue) {
    const command = source.commands.get(commandId);
    const original = chat.blocks.find((block) => block.block_id === userBlockId(commandId));

    if (command === undefined || original === undefined) {
      continue;
    }

    target.commands.set(commandId, {
      ...command,
      receipt: { ...command.receipt, conversation_id: moved.id },
    });
    moved.queue.push(commandId);
    blocks.push({ ...original, ordinal: first + blocks.length, run_id: null });
  }

  return blocks;
}

function carryAttachments(ends: FoundEnds, moved: MockConversation): void {
  for (const block of moved.blocks) {
    for (const file of block.kind === "user_text" ? (block.attachments ?? []) : []) {
      const upload = ends.source.uploads.get(file.attachment_id);

      if (upload !== undefined) {
        ends.target.uploads.set(file.attachment_id, { ...upload, conversationId: moved.id });
      }
    }
  }
}

function pendingFor(chat: MockConversation, sourceName: string): PendingSwitch {
  return {
    from: { harness: chat.harness, model: chat.defaultModel },
    from_controls: { ...chat.controls },
    kind: "moved",
    resumes: false,
    moved_from: sourceName,
  };
}

function link(transfer: MockTransfer, direction: "from" | "to", other: string): ChatMove {
  return {
    transfer_id: transfer.view.transfer_id,
    direction,
    stage: "moved",
    machine: direction === "to" ? transfer.targetName : transfer.sourceName,
    other_conversation_id: other,
  };
}

function archiveSource(ends: FoundEnds, transfer: MockTransfer): void {
  const { source, chat } = ends;

  chat.archivedAt = nowIso();
  chat.chatMove = link(transfer, "to", transfer.view.target_conversation_id);
  emit(source, chat, { runId: null, commandId: null }, { type: "conversation.archived", data: {} });
  emit(
    source,
    chat,
    { runId: null, commandId: null },
    {
      type: "conversation.moved_out",
      data: {
        transfer_id: transfer.view.transfer_id,
        target_name: transfer.targetName,
        target_conversation_id: transfer.view.target_conversation_id,
      },
    },
  );
}

/* the target chat appears only here, then the source is archived */
export function commitMockMove(ends: FoundEnds, transfer: MockTransfer): CommitResult {
  const { chat, target, source } = ends;
  const targetId = transfer.view.target_conversation_id;
  const projectId = folderFacts(source, chat, target, transfer.targetName).targetProjectId;
  const made = createMockConversation(target, {
    conversation_id: targetId,
    title: chat.title,
    cwd: null,
    harness: chat.harness,
    project_id: projectId,
    mode: projectId === null ? null : "worktree",
    subagents: chat.subagents,
  });
  const moved = target.conversations.get(targetId);

  if (made.kind !== "ok" || moved === undefined) {
    return { kind: "failed", reason: `${transfer.targetName} could not create the chat` };
  }

  const history = historyCopies(chat, targetId);
  const queued = carryQueue(ends, moved, history.length + 1);

  moved.defaultModel = chat.defaultModel;
  moved.controls = { ...chat.controls };
  upsertBlocks(moved, [...history, ...queued]);
  carryAttachments(ends, moved);
  moved.pausedReason = queued.length > 0 ? `moved from ${transfer.sourceName}` : null;
  /* the target worktree starts on the remote's branch */
  gitExtra(target, targetId).pushed = projectId !== null;
  moved.pendingSwitch = pendingFor(chat, transfer.sourceName);
  moved.chatMove = link(transfer, "from", chat.id);

  const none = { runId: null, commandId: null };

  emit(target, moved, none, {
    type: "conversation.blocks_moved",
    data: { first: 1, blocks: history.map(movedBlock) },
  });
  emit(target, moved, none, {
    type: "conversation.moved_in",
    data: {
      transfer_id: transfer.view.transfer_id,
      source_name: transfer.sourceName,
      source_conversation_id: chat.id,
      pending: pendingFor(chat, transfer.sourceName),
      blocks: history.length,
    },
  });
  archiveSource(ends, transfer);

  return { kind: "committed" };
}
