import type { AcpAgent } from "../../contract/agent/acp-agent-contract.ts";
import { agentName } from "../../handoff/handoff-agent-label.ts";
import type { TurnAgent } from "./transcript-turn-agent.ts";

/* the model when recorded, else the agent */
export function turnAgentLabel(agent: TurnAgent, acpAgents: readonly AcpAgent[]): string {
  return agent.model ?? agentName(agent, acpAgents);
}

export function sameTurnAgent(left: TurnAgent | null, right: TurnAgent | null): boolean {
  if (left === null || right === null) {
    return left === right;
  }

  return (
    left.harness === right.harness &&
    left.acp_agent === right.acp_agent &&
    left.model === right.model
  );
}
