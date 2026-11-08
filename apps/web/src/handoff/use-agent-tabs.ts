import type { AgentRef } from "../contract/transfer/handoff-contract.ts";
import { agentTabs, type AgentTab } from "./handoff-agent-tabs.ts";
import { modeBlockReason } from "./handoff-mode-block.ts";
import { useAgentChoices } from "./use-agent-choices.ts";
import type { AgentSwitch } from "./use-agent-switch.ts";

export type AgentRailSource = {
  current: AgentRef;
  pendingFrom: AgentRef | null;
  agentSwitch: AgentSwitch;
  chat: { mode: string; plan: string };
};

export function useAgentTabs(
  source: AgentRailSource,
  wanted: boolean,
  project: string | null = null,
): AgentTab[] {
  const agents = useAgentChoices(wanted, project);

  return agentTabs({
    current: source.current,
    pendingFrom: source.pendingFrom,
    agents,
    reason: source.agentSwitch.reason,
    modeBlock: (agent) => modeBlockReason(agent.harness, source.chat),
    pick: source.agentSwitch.choose,
  });
}
