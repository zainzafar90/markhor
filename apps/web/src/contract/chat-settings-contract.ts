import { readExact, readUuid } from "./contract-reader.ts";

export const SUBAGENTS = ["on", "off"] as const;

export type Subagents = (typeof SUBAGENTS)[number];

export type ChatSettings = { subagents: Subagents };

/* uncached_reread: the next turn misses the cache once */
export type ChatSettingsReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  subagents: Subagents;
  uncached_reread: boolean;
};

export function readChatSettings(value: unknown): ChatSettings {
  return { subagents: readExact(value, "settings", ["subagents"]).oneOf("subagents", SUBAGENTS) };
}

export function readChatSettingsReply(value: unknown): ChatSettingsReply {
  const reply = readExact(value, "settings_reply", [
    "environment_id",
    "replayed",
    "conversation_id",
    "subagents",
    "uncached_reread",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    subagents: reply.oneOf("subagents", SUBAGENTS),
    uncached_reread: reply.bool("uncached_reread"),
  };
}
