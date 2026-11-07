import type { TranscriptRow } from "../view/transcript-rows.ts";

const GROUP_KEY = "fold:";

/* turn row that replaced the reader row */
export function foldAnchorIndex(rows: readonly TranscriptRow[], key: string): number {
  if (rows.some((row) => row.key === key)) {
    return -1;
  }

  const blockId = key.startsWith(GROUP_KEY) ? key.slice(GROUP_KEY.length) : key;

  return rows.findIndex((row) => row.kind === "turn" && row.fold.ids.includes(blockId));
}
