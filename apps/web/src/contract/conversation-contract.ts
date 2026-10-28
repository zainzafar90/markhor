import { readOptionalAcpAgentId } from "./acp-agent-contract.ts";
import { CONTROL_KEYS, readControls, type AgentControls } from "./agent-controls-contract.ts";
import {
  readExact,
  readNullableUuid,
  readOptionalStr,
  readOptionalUuid,
  readUuid,
  type Reader,
} from "./contract-reader.ts";
import { readConversationMarks, type ConversationMarks } from "./conversation-marks-contract.ts";
import { readPendingSwitch, type PendingSwitch } from "./handoff-contract.ts";
import { readChatMove, type ChatMove } from "./transfer-link-contract.ts";
import { HARNESSES, type Harness } from "./harness-contract.ts";
import { SUBAGENTS, type Subagents } from "./chat-settings-contract.ts";

export const CONVERSATION_STATUSES = [
  "idle",
  "queued",
  "running",
  "paused",
  "needs_attention",
] as const;

export type ConversationStatus = (typeof CONVERSATION_STATUSES)[number];

export const TITLE_SOURCES = ["auto", "user"] as const;

export type TitleSource = (typeof TITLE_SOURCES)[number];

/* worktree needs a project; null means in_folder */
export const CONVERSATION_MODES = ["in_folder", "worktree"] as const;

export type ConversationMode = (typeof CONVERSATION_MODES)[number];

export const ATTENTION_KINDS = ["approval", "question", "recovery"] as const;

export type AttentionKind = (typeof ATTENTION_KINDS)[number];

export type ConversationSummary = AgentControls & {
  conversation_id: string;
  title: string;
  status: ConversationStatus;
  last_activity_at: string;
  queue_paused_reason: string | null;
  harness: Harness;
  /* acp chats only */
  acp_agent?: string;
  /* "default": the agent's own default */
  default_model: string;
  /* seq of the last settings change; 0: never */
  settings_revision: number;
  attention: AttentionKind | null;
  project_id: string | null;
  worktree_id: string | null;
  archived: boolean;
  /* seq of the last finished or needs-you output; 0: none */
  output_seq: number;
  marks: ConversationMarks;
  /* the chat whose agent started this one; absent: a person did */
  started_by?: string;
  pending_switch?: PendingSwitch;
  /* absent: the Default account */
  account_id?: string;
  /* set while moving, once moved away, and on a chat that arrived by a move */
  chat_move?: ChatMove;
};

export type ConversationList = {
  environment_id: string;
  conversations: ConversationSummary[];
};

export type CreateConversation = {
  conversation_id: string;
  title: string | null;
  cwd: string | null;
  harness: Harness | null;
  /* acp only: which configured agent */
  acp_agent?: string;
  project_id: string | null;
  mode: ConversationMode | null;
  /* absent: the harness default */
  subagents?: Subagents | null;
  /* worktree mode: a branch or commit; absent: the checked-out HEAD */
  base?: string;
  /* worktree mode: continue in this idle worktree instead */
  reuse_worktree?: string;
};

function readSummary(value: unknown, path: string): ConversationSummary {
  const summary = readExact(
    value,
    path,
    [
      "conversation_id",
      "title",
      "status",
      "last_activity_at",
      "queue_paused_reason",
      "harness",
      "default_model",
      "settings_revision",
      ...CONTROL_KEYS,
      "attention",
      "project_id",
      "worktree_id",
      "archived",
      "output_seq",
      "marks",
    ],
    ["started_by", "acp_agent", "pending_switch", "account_id", "chat_move"],
  );

  return {
    conversation_id: readUuid(summary, "conversation_id"),
    title: summary.str("title"),
    status: summary.oneOf("status", CONVERSATION_STATUSES),
    last_activity_at: summary.str("last_activity_at"),
    queue_paused_reason: summary.nullableStr("queue_paused_reason"),
    harness: summary.oneOf("harness", HARNESSES),
    ...readOptionalAcpAgentId(summary, "acp_agent"),
    default_model: summary.str("default_model"),
    settings_revision: summary.uint("settings_revision"),
    ...readControls(summary),
    attention: summary.nullableOneOf("attention", ATTENTION_KINDS),
    project_id: readNullableUuid(summary, "project_id"),
    worktree_id: readNullableUuid(summary, "worktree_id"),
    archived: summary.bool("archived"),
    output_seq: summary.uint("output_seq"),
    marks: readConversationMarks(summary.raw("marks"), `${path}.marks`),
    ...readStartedBy(summary),
    ...readPendingSwitchField(summary, path),
    ...(summary.raw("account_id") === undefined
      ? {}
      : { account_id: readUuid(summary, "account_id") }),
    ...readChatMoveField(summary, path),
  };
}

function readStartedBy(summary: Reader): { started_by?: string } {
  if (summary.raw("started_by") === undefined) {
    return {};
  }

  return { started_by: readUuid(summary, "started_by") };
}

function readPendingSwitchField(summary: Reader, path: string): { pending_switch?: PendingSwitch } {
  const pending = summary.raw("pending_switch");

  if (pending === undefined || pending === null) {
    return {};
  }

  return { pending_switch: readPendingSwitch(pending, `${path}.pending_switch`) };
}

function readChatMoveField(summary: Reader, path: string): { chat_move?: ChatMove } {
  const link = summary.raw("chat_move");

  if (link === undefined || link === null) {
    return {};
  }

  return { chat_move: readChatMove(link, `${path}.chat_move`) };
}

export function readConversationList(value: unknown): ConversationList {
  const list = readExact(value, "conversations", ["environment_id", "conversations"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    conversations: list
      .list("conversations")
      .map((item, index) => readSummary(item, `conversations[${index}]`)),
  };
}

export function readCreateConversation(value: unknown): CreateConversation {
  const body = readExact(
    value,
    "create",
    ["conversation_id", "title", "cwd"],
    ["harness", "acp_agent", "project_id", "mode", "subagents", "base", "reuse_worktree"],
  );
  const base = readOptionalStr(body, "base");
  const reuse = readOptionalUuid(body, "reuse_worktree");

  return {
    conversation_id: readUuid(body, "conversation_id"),
    title: body.nullableStr("title"),
    cwd: body.nullableStr("cwd"),
    harness: body.nullableOneOf("harness", HARNESSES),
    ...readOptionalAcpAgentId(body, "acp_agent"),
    project_id: readOptionalUuid(body, "project_id"),
    mode: body.nullableOneOf("mode", CONVERSATION_MODES),
    subagents: body.nullableOneOf("subagents", SUBAGENTS),
    ...(base !== null && { base }),
    ...(reuse !== null && { reuse_worktree: reuse }),
  };
}
