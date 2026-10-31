import { readProjectSearchResults, readProjectSearchWarm } from "./project-search-contract.ts";

export const PROJECT_SEARCH_READERS: Record<string, (value: unknown) => unknown> = {
  "project-search-results.json": readProjectSearchResults,
  "project-search-warm.json": readProjectSearchWarm,
};
