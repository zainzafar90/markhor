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
