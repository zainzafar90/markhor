import { useQueries } from "@tanstack/react-query";

import { useAccounts } from "../accounts/use-accounts.ts";
import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import type { AgentModels } from "../contract/model-list-contract.ts";
import { fetchAgentModels } from "../models/model-list-fetch.ts";
import { LIST_FRESH_MS, modelListKey } from "../models/model-list-query.ts";
import { agentChoices } from "./handoff-choices.ts";
import type { AgentChoice } from "./handoff-picker-items.ts";

export function useAgentChoices(wanted: boolean): AgentChoice[] {
  const session = useAppSession();
  const accounts = useAccounts(wanted);
  const { environment } = useSyncSnapshot();
  const harnesses = environment?.harnesses ?? [];
  const listed = harnesses.filter((harness) => harness !== "acp");
  const lists = useQueries({
    queries: listed.map((harness) => ({
      queryKey: modelListKey(session.environment.key, harness),
      queryFn: () => fetchAgentModels(session, harness),
      enabled: wanted,
      staleTime: LIST_FRESH_MS,
    })),
  });
  const models: Partial<Record<Harness, AgentModels>> = {};

  listed.forEach((harness, index) => {
    const data = lists[index]?.data;

    if (data) {
      models[harness] = data;
    }
  });

  return agentChoices({ harnesses, acpAgents: environment?.acp_agents ?? [], models, accounts });
}
