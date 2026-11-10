import {
  NO_PR_FILTER,
  type PrListFilter,
  type PrListRow,
} from "../../../contract/git/pull-request-list-contract.ts";

export function filterQuery(filter: PrListFilter): Record<string, string | null> {
  return {
    state: filter.state === NO_PR_FILTER.state ? null : filter.state,
    mine: filter.mine ? "1" : null,
    review_requested: filter.review_requested ? "1" : null,
    draft: filter.draft ? "1" : null,
    label: filter.label,
  };
}

/* one cache slot per distinct filter */
export function filterKey(filter: PrListFilter): string {
  return JSON.stringify(filter);
}

export function filterActive(filter: PrListFilter): boolean {
  return filterKey(filter) !== filterKey(NO_PR_FILTER);
}

/* from loaded rows; no extra call */
export function seenLabels(rows: readonly PrListRow[], chosen: string | null): string[] {
  const names = new Set(rows.flatMap((row) => row.labels));

  if (chosen !== null) {
    names.add(chosen);
  }

  return [...names].toSorted((left, right) => left.localeCompare(right));
}

type CachedList = { pages?: readonly { kind: string; list?: { rows: PrListRow[] } }[] };

/* rows of every filter's cached pages */
export function cachedRows(entries: readonly (readonly [unknown, unknown])[]): PrListRow[] {
  return entries.flatMap(([, data]) =>
    ((data as CachedList | undefined)?.pages ?? []).flatMap((page) =>
      page.kind === "ok" ? (page.list?.rows ?? []) : [],
    ),
  );
}

/* mock of the host's search */
export function rowMatches(row: PrListRow, filter: PrListFilter): boolean {
  const open = row.state === "open" || row.state === "draft";
  const stateOk = filter.state === "open" ? open : row.state === filter.state;

  return (
    stateOk &&
    (!filter.mine || row.author === "zain") &&
    (!filter.review_requested || row.reason === "review_requested") &&
    (!filter.draft || row.draft) &&
    (filter.label === null || row.labels.includes(filter.label))
  );
}
