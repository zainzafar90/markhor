import { serverGroup } from "./bench-composer.ts";
import { agentsGates, agentsNotes } from "./bench-gates-agents.ts";
import { agentsSizes } from "./bench-sizes-agents.ts";
import { runAgents } from "./scenario-agents.ts";

export const agentsRun = serverGroup(
  "S45 agent CLIs",
  ({ artifacts, quick }) => runAgents(artifacts, agentsSizes(quick)),
  agentsGates,
  agentsNotes,
);
