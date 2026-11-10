import { useInfiniteQuery } from "@tanstack/react-query";

import { useAppSession } from "../../app/app-context.tsx";
import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import { NO_PR_FILTER } from "../../contract/git/pull-request-list-contract.ts";
import { prListQuery } from "../../pull-requests/pane/pr-queries.ts";
import { prMatches } from "./pr-items.ts";

type PrRows = { rows: readonly PrListRow[]; note: string | null; waiting: boolean };

const NONE: PrRows = { rows: [], note: null, waiting: false };

/* null query: nothing fetched */
export function usePrRows(
  projectId: string | null,
  query: string | null,
  offline: boolean,
): PrRows {
  const session = useAppSession();
  const active = query !== null && projectId !== null;
  const list = useInfiniteQuery({
    ...prListQuery(session, projectId ?? "", NO_PR_FILTER),
    enabled: active,
  });

  if (query === null) {
    return NONE;
  }

  if (projectId === null) {
    return { ...NONE, note: "Pull requests need a project" };
  }

  const pages = list.data?.pages ?? [];
  const rows = pages.flatMap((page) => (page.kind === "ok" ? page.list.rows : []));
  const failed = pages.at(-1)?.kind === "failed" || list.isError;
  const found = prMatches(rows, query);

  if (found.length === 0 && failed) {
    return {
      ...NONE,
      note: offline ? "Offline: pull requests can't be listed" : "Couldn't list pull requests",
    };
  }

  if (list.isPending) {
    return { rows: [], note: "Listing pull requests…", waiting: true };
  }

  return {
    rows: found,
    note: found.length === 0 ? "No matching pull requests" : null,
    waiting: false,
  };
}
