import { useQuery } from "@tanstack/react-query";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import type { AgentModels } from "../contract/model-list-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";
import type { ModelList } from "./model-choices.ts";

/* the server holds lists for 10 minutes */
const LIST_FRESH_MS = 10 * 60 * 1000;

/* asks only once wanted: probes can take seconds */
export function useModelList(harness: Harness, wanted: boolean): ModelList {
  const session = useAppSession();
  const query = useQuery({
    queryKey: [...envRootKey(session.environment.key), "models", harness],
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

  if (query.data) {
    return { kind: "listed", agent: query.data };
  }

  if (query.error) {
    return { kind: "failed", message: query.error.message };
  }

  return { kind: "loading" };
}
