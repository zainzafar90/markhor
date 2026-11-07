import { readExact } from "../contract-reader.ts";

export const MCP_STATES = [
  "connected",
  "pending",
  "failed",
  "needs_auth",
  "disabled",
  "unknown",
  "removed",
] as const;

export type McpState = (typeof MCP_STATES)[number];

/* one server as the agent reported it */
export type McpServerState = { name: string; state: McpState };

export type McpEventBody = { type: "run.mcp_server"; data: McpServerState };

export function readMcpServer(value: unknown, path: string): McpServerState {
  const server = readExact(value, path, ["name", "state"]);

  return { name: server.str("name"), state: server.oneOf("state", MCP_STATES) };
}
