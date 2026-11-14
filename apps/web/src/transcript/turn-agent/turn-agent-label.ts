import type { AcpAgent } from "../../contract/agent/acp-agent-contract.ts";
import type { ModelInfo } from "../../contract/agent/model-list-contract.ts";
import { agentName } from "../../handoff/handoff-agent-label.ts";
import { runModelName } from "../../models/model-choices.ts";
import type { TurnAgent } from "./transcript-turn-agent.ts";

const CLAUDE_ID = /^claude-[a-z]+-\d/;

/* picker name, then parsed id, else the agent */
export function turnAgentLabel(
  agent: TurnAgent,
  acpAgents: readonly AcpAgent[],
  models: readonly ModelInfo[] | null = null,
): string {
  const { model } = agent;
  const listed = models?.find((entry) => entry.id === model)?.label;

  if (model === undefined) {
    return agentName(agent, acpAgents);
  }

  if (listed !== undefined) {
    return listed;
  }

  return CLAUDE_ID.test(model) ? runModelName(model) : agentName(agent, acpAgents);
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
