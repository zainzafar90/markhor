import { readExact, readUuid } from "./contract-reader.ts";
import { HARNESSES, type Harness } from "./harness-contract.ts";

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
  attention: AttentionKind | null;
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
};

export type ConversationCreatedReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  title: string;
  cwd: string;
  default_model: string;
  harness: Harness;
};

function readSummary(value: unknown, path: string): ConversationSummary {
  const summary = readExact(value, path, [
    "conversation_id",
    "title",
    "status",
    "last_activity_at",
    "queue_paused_reason",
    "harness",
    "attention",
  ]);

  return {
    conversation_id: readUuid(summary, "conversation_id"),
    title: summary.str("title"),
    status: summary.oneOf("status", CONVERSATION_STATUSES),
    last_activity_at: summary.str("last_activity_at"),
    queue_paused_reason: summary.nullableStr("queue_paused_reason"),
    harness: summary.oneOf("harness", HARNESSES),
    attention: summary.nullableOneOf("attention", ATTENTION_KINDS),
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
  const body = readExact(value, "create", ["conversation_id", "title", "cwd"], ["harness"]);

  return {
    conversation_id: readUuid(body, "conversation_id"),
    title: body.nullableStr("title"),
    cwd: body.nullableStr("cwd"),
    harness: body.nullableOneOf("harness", HARNESSES),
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
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    title: reply.str("title"),
    cwd: reply.str("cwd"),
    default_model: reply.str("default_model"),
    harness: reply.oneOf("harness", HARNESSES),
  };
}
