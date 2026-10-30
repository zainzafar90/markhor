import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { Harness } from "../contract/harness-contract.ts";
import type { ModelFavourite } from "../contract/model-favourites-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";
import { createInflight, withFavourite } from "./model-favourites.ts";

export type ModelFavouritesState = {
  list: readonly ModelFavourite[];
  problem: string | null;
  set(harness: Harness, model: string, favourite: boolean): void;
  refresh(): void;
};

const FRESH_MS = 60_000;

/* optimistic; a failure refetches the server's list */
export function useModelFavourites(wanted: boolean): ModelFavouritesState {
  const session = useAppSession();
  const client = useQueryClient();
  const [problem, setProblem] = useState<string | null>(null);
  const [inflight] = useState(createInflight);
  const queryKey = [...envRootKey(session.environment.key), "model-favourites"];
  const query = useQuery({
    queryKey,
    queryFn: async (): Promise<ModelFavourite[]> => {
      const result = await session.api.listFavourites();

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value.favourites;
    },
    enabled: wanted,
    staleTime: FRESH_MS,
  });

  async function set(harness: Harness, model: string, favourite: boolean): Promise<void> {
    const change = { harness, model, favourite };

    setProblem(null);
    client.setQueryData<ModelFavourite[]>(queryKey, (list) => withFavourite(list ?? [], change));
    inflight.start();

    const result = await session.api.setFavourite(change);
    const newest = inflight.settle();

    if (result.kind === "ok") {
      if (newest) {
        client.setQueryData(queryKey, result.value.favourites);
      }

      return;
    }

    setProblem(`Favourite not saved: ${failureMessage(result, session.reportUnauthorized)}`);
    void client.invalidateQueries({ queryKey, exact: true });
  }

  return {
    list: query.data ?? [],
    problem: problem ?? (query.error ? `Favourites unavailable: ${query.error.message}` : null),
    set: (harness, model, favourite) => void set(harness, model, favourite),
    /* another device may have starred since */
    refresh: () => void client.invalidateQueries({ queryKey, exact: true }),
  };
}
