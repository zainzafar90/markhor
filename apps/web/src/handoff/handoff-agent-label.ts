import type { AcpAgent } from "../contract/acp-agent-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";

const SHORT_LABEL: Record<Harness, string> = { ...HARNESS_LABEL, claude: "Claude" };

export function agentName(
  agent: { harness: Harness; acp_agent?: string },
  acpAgents: readonly AcpAgent[],
): string {
  if (agent.harness === "acp" && agent.acp_agent !== undefined) {
    return acpAgents.find((each) => each.id === agent.acp_agent)?.label ?? agent.acp_agent;
  }

  return SHORT_LABEL[agent.harness];
}
