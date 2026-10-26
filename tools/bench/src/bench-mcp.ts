import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { mcpGates, mcpNotes } from "./bench-gates-mcp.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { runMcp } from "./scenario-mcp.ts";

const WAIT_SECONDS = 10;

/* server only: one run serves every engine */
export async function mcpRun({ lanes, artifacts }: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S46 agent MCP server");

  const result = await runMcp(artifacts, WAIT_SECONDS);

  return sameForEveryEngine(lanes, runOf(mcpGates(result), mcpNotes(), result));
}
