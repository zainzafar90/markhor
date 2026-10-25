import type { Subagents } from "../contract/chat-settings-contract.ts";
import type { ApprovalStatus, Decision } from "../contract/approval-contract.ts";
import type { Block, BlockPage } from "../contract/block-contract.ts";
import type { CommandStatus, Receipt } from "../contract/command-contract.ts";
import type { ConversationMode, TitleSource } from "../contract/conversation-contract.ts";
import type { EventBody, ZenroEvent } from "../contract/event-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type {
  AgentQuestion,
  QuestionAnswerBody,
  QuestionStatus,
} from "../contract/question-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { foldEvent } from "../transcript/transcript-fold.ts";
import { createWorkspace, type MockWorkspace } from "./workspace/mock-workspace-state.ts";

export type MockCommand = {
  receipt: Receipt;
  text: string;
  status: CommandStatus;
  runId: string | null;
};

export type MockConversation = {
  id: string;
  title: string;
  titleSource: TitleSource | null;
  cwd: string;
  requestedTitle: string | null;
  requestedCwd: string | null;
  harness: Harness;
  subagents: Subagents;
  defaultModel: string;
  blocks: Block[];
  positions: Map<string, number>;
  queue: string[];
  pausedReason: string | null;
  activeRun: { runId: string; commandId: string; stop: () => void } | null;
  revision: number;
  lastActivityAt: string;
  projectId: string | null;
  worktreeId: string | null;
  mode: ConversationMode | null;
  archivedAt: string | null;
};

export type MockApproval = {
  id: string;
  conversationId: string;
  runId: string;
  commandId: string;
  status: ApprovalStatus;
  onDecided(decision: Decision): void;
};

export type MockQuestion = {
  id: string;
  conversationId: string;
  runId: string;
  commandId: string;
  status: QuestionStatus;
  questions: AgentQuestion[];
  body: QuestionAnswerBody | null;
  onAnswered(body: QuestionAnswerBody): void;
};

export type MockJournal = {
  environmentId: string;
  harnesses: readonly Harness[];
  generation: number;
  seq: number;
  events: ZenroEvent[];
  conversations: Map<string, MockConversation>;
  commands: Map<string, MockCommand>;
  blobs: Map<string, string>;
  approvals: Map<string, MockApproval>;
  questions: Map<string, MockQuestion>;
  listeners: Set<(event: ZenroEvent) => void>;
  workspace: MockWorkspace;
};

/* the first harness is the server default */
export function createJournal(harnesses: readonly Harness[], home = "/home/zain"): MockJournal {
  return {
    environmentId: uuidV7(),
    harnesses,
    generation: 1,
    seq: 0,
    events: [],
    conversations: new Map(),
    commands: new Map(),
    blobs: new Map(),
    approvals: new Map(),
    questions: new Map(),
    listeners: new Set(),
    workspace: createWorkspace(home),
  };
}

export function nowIso(): string {
  return new Date().toISOString().replace(/\.\d{3}Z$/, "Z");
}

function upsertBlocks(conversation: MockConversation, changed: readonly Block[]): void {
  for (const block of changed) {
    const position = conversation.positions.get(block.block_id);

    if (position === undefined) {
      conversation.positions.set(block.block_id, conversation.blocks.length);
      conversation.blocks.push(block);
    } else if (conversation.blocks[position]?.ordinal === block.ordinal) {
      conversation.blocks[position] = block;
    } else {
      moveToEnd(conversation, position, block);
    }
  }
}

function moveToEnd(conversation: MockConversation, position: number, block: Block): void {
  conversation.blocks.splice(position, 1);
  conversation.blocks.push(block);
  conversation.positions.clear();
  conversation.blocks.forEach((each, index) => conversation.positions.set(each.block_id, index));
}

export function lastOrdinal(conversation: MockConversation): number {
  return conversation.blocks.at(-1)?.ordinal ?? 0;
}

export function emit(
  journal: MockJournal,
  conversation: MockConversation,
  ids: { runId: string | null; commandId: string | null },
  body: EventBody,
): ZenroEvent {
  journal.seq += 1;
  conversation.lastActivityAt = nowIso();

  const event: ZenroEvent = {
    environment_id: journal.environmentId,
    journal_generation: journal.generation,
    seq: journal.seq,
    conversation_id: conversation.id,
    run_id: ids.runId,
    command_id: ids.commandId,
    at: conversation.lastActivityAt,
    ...body,
  };

  const folded = foldEvent(event, {
    get: (blockId) => {
      const position = conversation.positions.get(blockId);
      return position === undefined ? undefined : conversation.blocks[position];
    },
    nextOrdinal: () => lastOrdinal(conversation) + 1,
  });

  upsertBlocks(conversation, folded);
  journal.events.push(event);
  journal.listeners.forEach((listener) => listener(event));

  return event;
}

function firstAtOrAfter(blocks: readonly Block[], ordinal: number): number {
  let low = 0;
  let high = blocks.length;

  while (low < high) {
    const middle = (low + high) >> 1;

    if ((blocks[middle]?.ordinal ?? 0) < ordinal) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low;
}

export function readPage(
  journal: MockJournal,
  conversation: MockConversation,
  before: number | null,
  limit: number,
): BlockPage {
  const end =
    before === null ? conversation.blocks.length : firstAtOrAfter(conversation.blocks, before);
  const start = Math.max(0, end - limit);
  const blocks = conversation.blocks.slice(start, end).toReversed();

  return {
    environment_id: journal.environmentId,
    journal_generation: journal.generation,
    seq: journal.seq,
    blocks,
    next_before: start > 0 ? (blocks.at(-1)?.ordinal ?? null) : null,
  };
}
