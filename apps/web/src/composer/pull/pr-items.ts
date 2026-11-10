import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";

const MAX_ROWS = 20;
const MAX_TITLE = 120;

export function prMatches(rows: readonly PrListRow[], query: string): PrListRow[] {
  const needle = query.toLowerCase();

  return rows
    .filter(
      (row) =>
        String(row.number).startsWith(needle) ||
        (!/^\d+$/.test(needle) && row.title.toLowerCase().includes(needle)),
    )
    .slice(0, MAX_ROWS);
}

export function prInsert(row: PrListRow): string {
  const title = row.title
    .replace(/[\r\n\t[\]]+/g, " ")
    .trim()
    .slice(0, MAX_TITLE);

  return `[#${row.number} ${title}](${row.url}) `;
}
