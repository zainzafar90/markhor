import type { QueryClient } from "@tanstack/react-query";

import { isRecord } from "../../contract/contract-reader.ts";
import type { PrPart, PrUpdated } from "../../contract/git/pull-request-facts-contract.ts";

const FAMILY = "pr";
const PROJECT_AT = 3;
const NUMBER_AT = 4;
const SECTION_AT = 5;

/* the list rows show only the header and the checks */
const LIST_PARTS: readonly PrPart[] = ["header", "checks"];

/* only a detail read names its repository */
function repoOf(data: unknown): string | null {
  if (!isRecord(data) || !isRecord(data["detail"])) {
    return null;
  }

  const header = data["detail"]["header"];

  return isRecord(header) && typeof header["repo"] === "string" ? header["repo"] : null;
}

/* the detail read carries the checks; patches and drafts never match */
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
    return update.parts.some((part) => LIST_PARTS.includes(part));
  }

  if (key[NUMBER_AT] !== update.number || key[SECTION_AT] !== "detail") {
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
