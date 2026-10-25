import { readExact, readOptionalStr, readUuid } from "./contract-reader.ts";

export const SUBAGENTS = ["on", "off"] as const;

export type Subagents = (typeof SUBAGENTS)[number];

/* null fields stay unchanged; all null is invalid */
export type ChatSettings = { subagents: Subagents | null; default_model: string | null };

/* uncached_reread: the next turn misses the cache once */
export type ChatSettingsReply = {
  environment_id: string;
  replayed: boolean;
  conversation_id: string;
  subagents: Subagents;
  default_model: string;
  uncached_reread: boolean;
};

export function readChatSettings(value: unknown): ChatSettings {
  const settings = readExact(value, "settings", [], ["subagents", "default_model"]);

  return {
    subagents: settings.nullableOneOf("subagents", SUBAGENTS),
    default_model: readOptionalStr(settings, "default_model"),
  };
}

export function readChatSettingsReply(value: unknown): ChatSettingsReply {
  const reply = readExact(value, "settings_reply", [
    "environment_id",
    "replayed",
    "conversation_id",
    "subagents",
    "default_model",
    "uncached_reread",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    conversation_id: readUuid(reply, "conversation_id"),
    subagents: reply.oneOf("subagents", SUBAGENTS),
    default_model: reply.str("default_model"),
    uncached_reread: reply.bool("uncached_reread"),
  };
}
