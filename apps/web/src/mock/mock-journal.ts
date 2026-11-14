import type { AgentControls } from "../contract/agent/agent-controls-contract.ts";
import type {
  BackgroundTask,
  BackgroundTasksUpdate,
} from "../contract/background/background-tasks-contract.ts";
import type { AttachmentRef, UploadState } from "../contract/workspace/attachment-contract.ts";
import type { Subagents } from "../contract/conversation/chat-settings-contract.ts";
import type { ApprovalStatus, Decision } from "../contract/run/approval-contract.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { CommandStatus, Receipt } from "../contract/run/command-contract.ts";
import type {
  ConversationMode,
  TitleSource,
} from "../contract/conversation/conversation-contract.ts";
import type { EventBody, MarkhorEvent } from "../contract/run/event-contract.ts";
import type { ToolOutputFrame } from "../contract/run/tool-output-contract.ts";
import type { PendingSwitch } from "../contract/transfer/handoff-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ChatMove } from "../contract/transfer/transfer-link-contract.ts";
import type {
  AgentQuestion,
  QuestionAnswerBody,
  QuestionStatus,
} from "../contract/run/question-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { foldEvent } from "../transcript/fold/transcript-fold.ts";
import { upsertBlocks } from "./mock-block-order.ts";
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
  requestedBranch?: string;
  harness: Harness;
  subagents: Subagents;
  defaultModel: string;
  controls: AgentControls;
  blocks: Block[];
  positions: Map<string, number>;
  queue: string[];
  pausedReason: string | null;
  /* command whose run end paused the queue */
  pausedBy: string | null;
  activeRun: {
    runId: string;
    startedAt: string;
    commandId: string;
    stop: () => void;
    steer: (text: string) => void;
  } | null;
  revision: number;
  lastActivityAt: string;
  projectId: string | null;
  worktreeId: string | null;
  mode: ConversationMode | null;
  archivedAt: string | null;
  /* the chat whose agent started this one */
  startedBy?: string;
  pendingSwitch?: PendingSwitch;
  /* absent: the Default account */
  account?: string;
  /* by agent, then account: harness or harness#account */
  agentRuns?: Record<string, number>;
  chatMove?: ChatMove;
  /* awake: the agent acts alone */
  background?: { tasks: BackgroundTask[]; awake: boolean; wakeupAt?: number };
  /* summary fields of the last run */
  cache?: { last_model_at: string; context_tokens: number };
};

/* bytes stay in memory, like a server disk */
export type MockUpload = {
  conversationId: string;
  ref: AttachmentRef;
  parts: Blob[];
  received: number;
  state: UploadState;
  thumbnail: Blob | null;
};

type MockApproval = {
  id: string;
  conversationId: string;
  runId: string;
  commandId: string;
  status: ApprovalStatus;
  onDecided(decision: Decision): void;
};

type MockQuestion = {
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
  events: MarkhorEvent[];
  conversations: Map<string, MockConversation>;
  commands: Map<string, MockCommand>;
  blobs: Map<string, string>;
  uploads: Map<string, MockUpload>;
  approvals: Map<string, MockApproval>;
  questions: Map<string, MockQuestion>;
  listeners: Set<(event: MarkhorEvent) => void>;
  /* live tool output, never journaled */
  live: Set<(frame: ToolOutputFrame) => void>;
  /* live background task updates, never journaled */
  background: Set<(update: BackgroundTasksUpdate) => void>;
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
    uploads: new Map(),
    approvals: new Map(),
    questions: new Map(),
    listeners: new Set(),
    live: new Set(),
    background: new Set(),
    workspace: createWorkspace(home),
  };
}

export function nowIso(): string {
  return new Date().toISOString().replace(/\.\d{3}Z$/, "Z");
}

export function lastOrdinal(conversation: MockConversation): number {
  return conversation.blocks.at(-1)?.ordinal ?? 0;
}

export function emit(
  journal: MockJournal,
  conversation: MockConversation,
  ids: { runId: string | null; commandId: string | null },
  body: EventBody,
): MarkhorEvent {
  journal.seq += 1;
  conversation.lastActivityAt = nowIso();

  const event: MarkhorEvent = {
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
    from: (ordinal) => conversation.blocks.filter((block) => block.ordinal >= ordinal),
    rewoundBy: (rewindId) => conversation.blocks.filter((block) => block.rewound === rewindId),
  });

  upsertBlocks(conversation, folded);
  journal.events.push(event);
  journal.listeners.forEach((listener) => listener(event));

  return event;
}
