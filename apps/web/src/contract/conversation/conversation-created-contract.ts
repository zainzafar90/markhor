import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import { SUBAGENTS, type Subagents } from "./chat-settings-contract.ts";
import { readExact, readNullableUuid, readUuid } from "../contract-reader.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";
import { readBaseFetch, type BaseFetch } from "../git/worktree-base-contract.ts";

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
  acp_agent?: string;
  /* only new worktrees fetch; replays never repeat */
  base_fetch?: BaseFetch;
};

export function readConversationCreatedReply(value: unknown): ConversationCreatedReply {
  const reply = readExact(
    value,
    "created",
    [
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
    ],
    ["acp_agent", "base_fetch"],
  );
  const fetch = reply.raw("base_fetch");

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
    ...readOptionalAcpAgentId(reply, "acp_agent"),
    ...(fetch !== undefined && { base_fetch: readBaseFetch(fetch, "created.base_fetch") }),
  };
}
