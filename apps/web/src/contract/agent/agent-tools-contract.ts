import { readExact, readNullableUuid, readOptionalFlag, readUuid } from "../contract-reader.ts";

export type ProjectAgentTools = { enabled: boolean; show: boolean; own_mcp: boolean };

export type ProjectAgentToolsReply = {
  environment_id: string;
  project_id: string;
  enabled: boolean;
  show: boolean;
  own_mcp: boolean;
};

const MCP_OUTCOMES = ["ok", "refused", "failed"] as const;

type McpOutcome = (typeof MCP_OUTCOMES)[number];

/* never holds arguments or text */
export type McpToolCall = {
  tool: string;
  outcome: McpOutcome;
  reason: string | null;
  target: string | null;
};

export function readProjectAgentTools(value: unknown): ProjectAgentTools {
  const body = readExact(value, "project_agent_tools", ["enabled"], ["show", "own_mcp"]);

  return {
    enabled: body.bool("enabled"),
    show: readOptionalFlag(body, "show"),
    own_mcp: readOptionalFlag(body, "own_mcp"),
  };
}

export function readProjectAgentToolsReply(value: unknown): ProjectAgentToolsReply {
  const reply = readExact(
    value,
    "project_agent_tools_reply",
    ["environment_id", "project_id", "enabled"],
    ["show", "own_mcp"],
  );

  return {
    environment_id: readUuid(reply, "environment_id"),
    project_id: readUuid(reply, "project_id"),
    enabled: reply.bool("enabled"),
    show: readOptionalFlag(reply, "show"),
    own_mcp: readOptionalFlag(reply, "own_mcp"),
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
