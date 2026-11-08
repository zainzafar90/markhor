import { useQueries } from "@tanstack/react-query";

import { useAccounts } from "../accounts/use-accounts.ts";
import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentModels } from "../contract/agent/model-list-contract.ts";
import { fetchAgentModels } from "../models/model-list-fetch.ts";
import { LIST_FRESH_MS, modelListKey } from "../models/model-list-queries.ts";
import { agentChoices, modelSources } from "./handoff-choices.ts";
import type { AgentChoice } from "./handoff-picker-items.ts";

export function useAgentChoices(wanted: boolean, project: string | null = null): AgentChoice[] {
  const session = useAppSession();
  const accounts = useAccounts(wanted);
  const { environment } = useSyncSnapshot();
  const harnesses = environment?.harnesses ?? [];
  const acpAgents = environment?.acp_agents ?? [];
  const sources = modelSources(harnesses, acpAgents, project);
  const lists = useQueries({
    queries: sources.map(({ harness, id, folder }) => ({
      queryKey: modelListKey(session.environment.key, harness, id, folder),
      queryFn: () => fetchAgentModels(session, harness, id, folder),
      enabled: wanted,
      staleTime: LIST_FRESH_MS,
    })),
  });
  const models: Partial<Record<Harness, AgentModels>> = {};
  const acpModels: Record<string, AgentModels> = {};

  sources.forEach(({ harness, id }, index) => {
    const data = lists[index]?.data;

    if (data && id !== null) {
      acpModels[id] = data;
    } else if (data) {
      models[harness] = data;
    }
  });

  return agentChoices({ harnesses, acpAgents, models, acpModels, accounts });
}
