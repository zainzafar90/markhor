import { readOptionalAcpAgentId } from "../agent/acp-agent-contract.ts";
import { readExact, readNullableUuid, type Reader } from "../contract-reader.ts";
import {
  readAgentSwitched,
  readModeNote,
  readMovedFrom,
  SWITCH_KINDS,
  type AgentSwitched,
  type SwitchKind,
} from "./handoff-contract.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

export type HandoffFacts = {
  agent: Harness;
  acp_agent?: string;
  model: string;
  /* the account's label when switched */
  account?: string;
  switch_kind: SwitchKind;
  brief_tokens: number | null;
  brief_blob_id: string | null;
  mode_note?: string;
  moved_from?: string;
};

export const HANDOFF_FACT_KEYS = [
  "agent",
  "model",
  "switch_kind",
  "brief_tokens",
  "brief_blob_id",
] as const;

export const HANDOFF_FACT_OPTIONAL = ["acp_agent", "mode_note", "account", "moved_from"] as const;

export type HandoffEventBody =
  | { type: "conversation.agent_switched"; data: AgentSwitched }
  | { type: "run.handoff"; data: HandoffFacts & { block_id: string } };

export function readHandoffFacts(facts: Reader): HandoffFacts {
  return {
    agent: facts.oneOf("agent", HARNESSES),
    ...readOptionalAcpAgentId(facts, "acp_agent"),
    model: facts.str("model"),
    ...(facts.raw("account") === undefined ? {} : { account: facts.str("account") }),
    switch_kind: facts.oneOf("switch_kind", SWITCH_KINDS),
    brief_tokens: facts.nullableUint("brief_tokens"),
    brief_blob_id: readNullableUuid(facts, "brief_blob_id"),
    ...readModeNote(facts),
    ...readMovedFrom(facts),
  };
}

export function readHandoffEvent(
  type: HandoffEventBody["type"],
  value: unknown,
  path: string,
): HandoffEventBody {
  if (type === "conversation.agent_switched") {
    return { type, data: readAgentSwitched(value, path) };
  }

  const data = readExact(value, path, ["block_id", ...HANDOFF_FACT_KEYS], HANDOFF_FACT_OPTIONAL);

  return { type, data: { block_id: data.str("block_id"), ...readHandoffFacts(data) } };
}
