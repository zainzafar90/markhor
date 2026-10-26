import type { QueryClient } from "@tanstack/react-query";

import type { PrUpdated } from "../contract/pull-request-facts-contract.ts";

const FAMILY = "pr";
const PROJECT_AT = 3;
const NUMBER_AT = 4;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/* only a detail read names its repository */
function repoOf(data: unknown): string | null {
  if (!isRecord(data) || !isRecord(data["detail"])) {
    return null;
  }

  const header = data["detail"]["header"];

  return isRecord(header) && typeof header["repo"] === "string" ? header["repo"] : null;
}

/* patches live under their own family and never match */
export function prUpdateMatches(
  key: readonly unknown[],
  data: unknown,
  envKey: string,
  update: PrUpdated,
): boolean {
  if (key[0] !== "env" || key[1] !== envKey || key[2] !== FAMILY || key.length <= PROJECT_AT) {
    return false;
  }

  if (key[NUMBER_AT] === "list") {
    return true;
  }

  if (key[NUMBER_AT] !== update.number) {
    return false;
  }

  const repo = repoOf(data);

  return repo === null || repo === update.repo;
}

/* a hidden page marks stale and reads when it is shown again */
export function invalidatePrUpdate(
  client: QueryClient,
  envKey: string,
  update: PrUpdated,
  pageVisible: boolean,
): Promise<void> {
  return client.invalidateQueries({
    predicate: (query) => prUpdateMatches(query.queryKey, query.state.data, envKey, update),
    refetchType: pageVisible ? "active" : "none",
  });
}
