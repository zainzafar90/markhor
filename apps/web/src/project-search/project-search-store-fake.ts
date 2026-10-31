import assert from "node:assert/strict";

import type { ApiResult } from "../api/markhor-api.ts";
import type { ProjectSearchResults } from "../contract/workspace/project-search-contract.ts";
import type { ParsedQuery, SearchInput } from "./project-search-queries.ts";

export const wait = (ms: number): Promise<void> =>
  new Promise((resolve) => setTimeout(resolve, ms));

export function results(query: string): ProjectSearchResults {
  return {
    environment_id: "01920000-0000-7000-8000-00000000e001",
    root: "/home/zain/site",
    query,
    files: [{ path: "a.ts", hits: [{ line: 1, text: query }], more: 0, more_capped: false }],
    capped: false,
    partial: false,
    indexing: false,
  };
}

export type Call = {
  query: ParsedQuery;
  signal: AbortSignal | undefined;
  answer(result: ApiResult<ProjectSearchResults>): void;
};

export function fakeSource(options: { settleMs?: number; slowMs?: number } = {}) {
  const calls: Call[] = [];
  const source = {
    api: {
      searchProject(
        _chat: string,
        query: ParsedQuery,
        signal?: AbortSignal,
      ): Promise<ApiResult<ProjectSearchResults>> {
        return new Promise((resolve) => {
          calls.push({ query, signal, answer: resolve });
        });
      },
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
    settleMs: () => options.settleMs ?? 5,
    slowMs: options.slowMs ?? 40,
  };

  return { calls, source };
}

export const ok = (query: string): ApiResult<ProjectSearchResults> => ({
  kind: "ok",
  status: 200,
  value: results(query),
});

export function input(raw: string, over: Partial<SearchInput> = {}): SearchInput {
  return { raw, caseSensitive: false, wholeWord: false, regex: false, ...over };
}
