import type { PrListRow } from "../../../contract/git/pull-request-list-contract.ts";

export type PrRowFilter = { author: string | null; reference: string };

export const NO_ROW_FILTER: PrRowFilter = { author: null, reference: "" };

export function rowFilterActive(filter: PrRowFilter): boolean {
  return filter.author !== null || filter.reference.trim() !== "";
}

/* from loaded rows; the chosen one stays */
export function seenAuthors(rows: readonly PrListRow[], chosen: string | null): string[] {
  const names = new Set(rows.map((row) => row.author));

  if (chosen !== null) {
    names.add(chosen);
  }

  return [...names].toSorted((left, right) => left.localeCompare(right));
}

function referenceMatches(row: PrListRow, reference: string): boolean {
  const needle = reference.trim().replace(/^#/, "").toLowerCase();

  if (needle === "") {
    return true;
  }

  if (/^\d+$/.test(needle)) {
    return String(row.number).startsWith(needle);
  }

  return [row.head_branch, row.base_branch].some((branch) => branch.toLowerCase().includes(needle));
}

export function applyRowFilter(rows: readonly PrListRow[], filter: PrRowFilter): PrListRow[] {
  return rows.filter(
    (row) =>
      (filter.author === null || row.author === filter.author) &&
      referenceMatches(row, filter.reference),
  );
}
