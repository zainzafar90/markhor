import { firstBlockId, type TranscriptRow } from "./transcript-rows.ts";

const ESTIMATES: Record<string, number> = {
  cmd: 72,
  txt: 140,
  rsn: 44,
  tool: 48,
  run: 12,
  apr: 150,
};

const GROUP_HEAD_ESTIMATE = 30;

export function estimateFor(row: TranscriptRow | undefined): number {
  if (row?.kind === "group" || row?.kind === "rewound" || row?.kind === "turn") {
    return GROUP_HEAD_ESTIMATE;
  }

  return ESTIMATES[row === undefined ? "" : (firstBlockId(row).split(":")[0] ?? "")] ?? 80;
}

/* fits: start at top; else past the end */
export function openingOffset(
  rows: readonly TranscriptRow[],
  view: number,
  padding: number,
): number {
  let height = padding;

  for (let index = rows.length - 1; index >= 0; index -= 1) {
    height += estimateFor(rows[index]);

    if (height > view) {
      return Number.MAX_SAFE_INTEGER;
    }
  }

  return 0;
}

/* first row index whose estimates fill the view */
export function fillFrom(
  rows: readonly TranscriptRow[],
  first: number,
  span: number,
  view: number,
): number {
  let height = span;
  let index = first;

  while (index > 0 && height < view) {
    index -= 1;
    height += estimateFor(rows[index]);
  }

  return index;
}
