import type { AcpAgent } from "../contract/acp-agent-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { AgentModels } from "../contract/model-list-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";
import type { AgentChoice } from "./handoff-picker-items.ts";

function modelsOf(list: AgentModels | undefined): AgentChoice["models"] {
  return (list?.models ?? [])
    .filter((model) => model.id !== DEFAULT_MODEL)
    .map((model) => ({ id: model.id, label: model.label }));
}

export function agentChoices(input: {
  harnesses: readonly Harness[];
  acpAgents: readonly AcpAgent[];
  models: Partial<Record<Harness, AgentModels>>;
}): AgentChoice[] {
  return input.harnesses.flatMap((harness): AgentChoice[] => {
    if (harness === "acp") {
      return input.acpAgents.map((agent) => ({
        harness,
        acp_agent: agent.id,
        label: agent.label,
        models: [],
      }));
    }

    return [{ harness, label: HARNESS_LABEL[harness], models: modelsOf(input.models[harness]) }];
  });
}
