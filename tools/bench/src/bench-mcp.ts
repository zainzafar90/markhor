import { serverGroup } from "./bench-composer.ts";
import { mcpGates, mcpNotes } from "./bench-gates-mcp.ts";
import { runMcp } from "./scenario-mcp.ts";

const WAIT_SECONDS = 10;

export const mcpRun = serverGroup(
  "S46 agent MCP server",
  ({ artifacts }) => runMcp(artifacts, WAIT_SECONDS),
  mcpGates,
  mcpNotes,
);
