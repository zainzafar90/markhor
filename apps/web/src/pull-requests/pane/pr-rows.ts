import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import { PR_GROUPS, type PrGroup } from "../../contract/git/pull-request-facts-contract.ts";

export const GROUP_LABELS: Record<PrGroup, string> = {
  needs_you: "Needs you",
  yours: "Yours",
  others: "Others",
};

export type RowGroup = { group: PrGroup; rows: PrListRow[] };

/* the server orders rows; groups keep that order */
export function groupRows(rows: readonly PrListRow[]): RowGroup[] {
  return PR_GROUPS.map((group) => ({
    group,
    rows: rows.filter((row) => row.group === group),
  })).filter((each) => each.rows.length > 0);
}

export function filterRows(rows: readonly PrListRow[], query: string): PrListRow[] {
  const needle = query.trim().toLowerCase();

  if (needle === "") {
    return [...rows];
  }

  return rows.filter((row) =>
    [row.title, row.head_branch, row.author, ...row.labels].some((text) =>
      text.toLowerCase().includes(needle),
    ),
  );
}
