import type { TranscriptRow } from "../view/transcript-rows.ts";

const GROUP_KEY = "fold:";

/* reader row, or the turn hiding it */
export function foldAnchorIndex(rows: readonly TranscriptRow[], key: string): number {
  const own = rows.findIndex((row) => row.key === key);

  if (own >= 0) {
    return own;
  }

  const blockId = key.startsWith(GROUP_KEY) ? key.slice(GROUP_KEY.length) : key;

  return rows.findIndex((row) => row.kind === "turn" && row.fold.ids.includes(blockId));
}

/* changes when a turn folds or unfolds */
export function turnSignature(rows: readonly TranscriptRow[]): string {
  return rows.flatMap((row) => (row.kind === "turn" ? [`${row.key}:${row.open}`] : [])).join("|");
}
