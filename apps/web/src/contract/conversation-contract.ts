import { readExact, readNullableUuid, readOptionalUuid, readUuid } from "./contract-reader.ts";
import { readConversationMarks, type ConversationMarks } from "./conversation-marks-contract.ts";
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

export type RenameConversation = { title: string };

export type ConversationRenamedReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  title: string;
};

export const ATTENTION_KINDS = ["approval", "question", "recovery"] as const;

export type AttentionKind = (typeof ATTENTION_KINDS)[number];

export type ConversationSummary = {
  conversation_id: string;
  title: string;
  status: ConversationStatus;
  last_activity_at: string;
  queue_paused_reason: string | null;
  harness: Harness;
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
  project_id: string | null;
  mode: ConversationMode | null;
  /* absent: the harness default */
  subagents?: Subagents | null;
};

export type ConversationCreatedReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  title: string;
  cwd: string;
  default_model: string;
  harness: Harness;
  project_id: string | null;
  worktree_id: string | null;
  subagents: Subagents;
};

function readSummary(value: unknown, path: string): ConversationSummary {
  const summary = readExact(value, path, [
    "conversation_id",
    "title",
    "status",
    "last_activity_at",
    "queue_paused_reason",
    "harness",
    "default_model",
    "settings_revision",
    "attention",
    "project_id",
    "worktree_id",
    "archived",
    "output_seq",
    "marks",
  ]);

  return {
    conversation_id: readUuid(summary, "conversation_id"),
    title: summary.str("title"),
    status: summary.oneOf("status", CONVERSATION_STATUSES),
    last_activity_at: summary.str("last_activity_at"),
    queue_paused_reason: summary.nullableStr("queue_paused_reason"),
    harness: summary.oneOf("harness", HARNESSES),
    default_model: summary.str("default_model"),
    settings_revision: summary.uint("settings_revision"),
    attention: summary.nullableOneOf("attention", ATTENTION_KINDS),
    project_id: readNullableUuid(summary, "project_id"),
    worktree_id: readNullableUuid(summary, "worktree_id"),
    archived: summary.bool("archived"),
    output_seq: summary.uint("output_seq"),
    marks: readConversationMarks(summary.raw("marks"), `${path}.marks`),
  };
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
    ["harness", "project_id", "mode", "subagents"],
  );

  return {
    conversation_id: readUuid(body, "conversation_id"),
    title: body.nullableStr("title"),
    cwd: body.nullableStr("cwd"),
    harness: body.nullableOneOf("harness", HARNESSES),
    project_id: readOptionalUuid(body, "project_id"),
    mode: body.nullableOneOf("mode", CONVERSATION_MODES),
    subagents: body.nullableOneOf("subagents", SUBAGENTS),
  };
}

export function readRenameConversation(value: unknown): RenameConversation {
  return { title: readExact(value, "rename", ["title"]).str("title") };
}

export function readConversationRenamedReply(value: unknown): ConversationRenamedReply {
  const reply = readExact(value, "renamed", [
    "environment_id",
    "replayed",
    "conversation_id",
    "title",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    title: reply.str("title"),
  };
}

export function readConversationCreatedReply(value: unknown): ConversationCreatedReply {
  const reply = readExact(value, "created", [
    "environment_id",
    "replayed",
    "conversation_id",
    "title",
    "cwd",
    "default_model",
    "harness",
    "project_id",
    "worktree_id",
    "subagents",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    title: reply.str("title"),
    cwd: reply.str("cwd"),
    default_model: reply.str("default_model"),
    harness: reply.oneOf("harness", HARNESSES),
    project_id: readNullableUuid(reply, "project_id"),
    worktree_id: readNullableUuid(reply, "worktree_id"),
    subagents: reply.oneOf("subagents", SUBAGENTS),
  };
}
