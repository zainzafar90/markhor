import type { AccountView } from "../contract/agent/account-contract.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentModels } from "../contract/agent/model-list-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";
import { listFolder } from "../models/model-list-queries.ts";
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
  acpModels?: Readonly<Record<string, AgentModels>>;
  /* absent: no accounts, every agent is just itself */
  accounts?: readonly AccountView[];
}): AgentChoice[] {
  return input.harnesses.flatMap((harness): AgentChoice[] => {
    if (harness === "acp") {
      return input.acpAgents.map((agent) => ({
        harness,
        acp_agent: agent.id,
        label: agent.label,
        models: modelsOf(input.acpModels?.[agent.id]),
      }));
    }

    const label = HARNESS_LABEL[harness];
    const models = modelsOf(input.models[harness]);
    const accounts = (input.accounts ?? []).filter((account) => account.harness === harness);

    if (accounts.length === 0) {
      return [{ harness, label, models }];
    }

    return [
      { harness, label: `${label} · Default`, models },
      ...accounts.map((account) => ({
        harness,
        account: account.account_id,
        label: `${label} · ${account.label}`,
        models: [],
      })),
    ];
  });
}

export type ModelSource = { harness: Harness; id: string | null; folder: string | null };

export function modelSources(
  harnesses: readonly Harness[],
  acpAgents: readonly { id: string }[],
  project: string | null,
): ModelSource[] {
  const plain = harnesses
    .filter((harness) => harness !== "acp")
    .map((harness) => ({ harness, id: null, folder: listFolder(harness, project) }));
  const acp = harnesses.includes("acp")
    ? acpAgents.map((agent) => ({ harness: "acp" as const, id: agent.id, folder: null }))
    : [];

  return [...plain, ...acp];
}
