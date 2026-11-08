import { useQuery, useQueryClient } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentModels } from "../contract/agent/model-list-contract.ts";
import type { ModelList } from "./model-choices.ts";
import { fetchAgentModels } from "./model-list-fetch.ts";
import { LIST_FRESH_MS, listFolder, modelListKey, refreshModelList } from "./model-list-queries.ts";

type ModelListQuery = { list: ModelList; refresh(): void };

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
export function useModelList(
  harness: Harness,
  wanted: boolean,
  acpAgent: string | null = null,
  project: string | null = null,
): ModelListQuery {
  const session = useAppSession();
  const client = useQueryClient();
  const folder = listFolder(harness, project);
  const queryKey = modelListKey(session.environment.key, harness, acpAgent, folder);
  const query = useQuery({
    queryKey,
    queryFn: () => fetchAgentModels(session, harness, acpAgent, folder),
    enabled: wanted,
    staleTime: LIST_FRESH_MS,
  });

  return {
    list: listOf(query.data, query.error, query.isFetching),
    refresh: () => refreshModelList(client, queryKey),
  };
}
