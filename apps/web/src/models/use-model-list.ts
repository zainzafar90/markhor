import { useQuery, useQueryClient } from "@tanstack/react-query";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import type { AgentModels } from "../contract/model-list-contract.ts";
import type { ModelList } from "./model-choices.ts";
import { LIST_FRESH_MS, modelListKey, refreshModelList } from "./model-list-query.ts";

export type ModelListQuery = { list: ModelList; refresh(): void };

function listOf(data: AgentModels | undefined, error: Error | null, asking: boolean): ModelList {
  if (data) {
    return { kind: "listed", agent: data };
  }

  if (error && !asking) {
    return { kind: "failed", message: error.message };
  }

  return { kind: "loading" };
}

/* asks only once wanted: probes can take seconds */
export function useModelList(harness: Harness, wanted: boolean): ModelListQuery {
  const session = useAppSession();
  const client = useQueryClient();
  const queryKey = modelListKey(session.environment.key, harness);
  const query = useQuery({
    queryKey,
    queryFn: async (): Promise<AgentModels> => {
      const result = await session.api.listModels(harness);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      const agent = result.value.agents.find((each) => each.harness === harness);

      if (!agent) {
        throw new Error(`the server listed no ${harness} models`);
      }

      return agent;
    },
    enabled: wanted,
    staleTime: LIST_FRESH_MS,
  });

  return {
    list: listOf(query.data, query.error, query.isFetching),
    refresh: () => refreshModelList(client, queryKey),
  };
}
