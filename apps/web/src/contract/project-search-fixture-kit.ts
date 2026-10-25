import { readProjectSearchResults } from "./project-search-contract.ts";

export const PROJECT_SEARCH_READERS: Record<string, (value: unknown) => unknown> = {
  "project-search-results.json": readProjectSearchResults,
};
