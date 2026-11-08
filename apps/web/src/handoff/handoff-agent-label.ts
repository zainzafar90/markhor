import { accountLabel } from "../accounts/accounts-model.ts";
import type { AccountView } from "../contract/agent/account-contract.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentIdentity } from "./handoff-agent-key.ts";
import { acpKey, HARNESS_LABEL, optionLabel } from "../harness/harness-choice.ts";

const SHORT_LABEL: Record<Harness, string> = { ...HARNESS_LABEL, claude: "Claude" };

export function agentName(
  agent: Pick<AgentIdentity, "harness" | "acp_agent">,
  acpAgents: readonly AcpAgent[],
): string {
  if (agent.harness === "acp" && agent.acp_agent !== undefined) {
    return optionLabel(acpKey(agent.acp_agent), acpAgents);
  }

  return SHORT_LABEL[agent.harness];
}

/* none means the Default account */
export function accountName(
  agent: AgentIdentity,
  acpAgents: readonly AcpAgent[],
  accounts: readonly AccountView[],
): string {
  const name = agentName(agent, acpAgents);

  if (agent.account === undefined) {
    return name;
  }

  return `${name} · ${accountLabel(agent.account, accounts)}`;
}
