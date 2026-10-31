import { readExact, readUuid } from "../contract-reader.ts";

export type RenameConversation = { title: string };

export type ConversationRenamedReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  title: string;
};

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
