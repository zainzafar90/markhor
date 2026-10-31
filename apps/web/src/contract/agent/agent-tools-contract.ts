import { readExact, readNullableUuid, readUuid } from "../contract-reader.ts";

export type ProjectAgentTools = { enabled: boolean };

export type ProjectAgentToolsReply = {
  environment_id: string;
  project_id: string;
  enabled: boolean;
};

export const MCP_OUTCOMES = ["ok", "refused", "failed"] as const;

export type McpOutcome = (typeof MCP_OUTCOMES)[number];

/* never holds arguments or text */
export type McpToolCall = {
  tool: string;
  outcome: McpOutcome;
  reason: string | null;
  target: string | null;
};

export function readProjectAgentTools(value: unknown): ProjectAgentTools {
  return { enabled: readExact(value, "project_agent_tools", ["enabled"]).bool("enabled") };
}

export function readProjectAgentToolsReply(value: unknown): ProjectAgentToolsReply {
  const reply = readExact(value, "project_agent_tools_reply", [
    "environment_id",
    "project_id",
    "enabled",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    project_id: readUuid(reply, "project_id"),
    enabled: reply.bool("enabled"),
  };
}

export function readMcpToolCall(value: unknown, path: string): McpToolCall {
  const call = readExact(value, path, ["tool", "outcome", "reason", "target"]);

  return {
    tool: call.str("tool"),
    outcome: call.oneOf("outcome", MCP_OUTCOMES),
    reason: call.nullableStr("reason"),
    target: readNullableUuid(call, "target"),
  };
}
