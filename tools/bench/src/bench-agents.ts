import { runOf, type Run } from "./bench-composer.ts";
import { sameForEveryEngine, type PerEngine } from "./bench-engine.ts";
import { agentsGates, agentsNotes } from "./bench-gates-agents.ts";
import type { GroupContext } from "./bench-group-context.ts";
import { agentsSizes } from "./bench-sizes-agents.ts";
import { runAgents } from "./scenario-agents.ts";

/* S45 talks to the server only, so one run stands for every engine */
export async function agentsRun({
  lanes,
  artifacts,
  quick,
}: GroupContext): Promise<PerEngine<Run>> {
  console.log("bench: S45 agent CLIs");

  const result = await runAgents(artifacts, agentsSizes(quick));

  return sameForEveryEngine(lanes, runOf(agentsGates(result), agentsNotes(result), result));
}
