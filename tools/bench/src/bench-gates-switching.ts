import { ms, type Gate, type Results } from "./bench-gates.ts";
import { percentile } from "./bench-stats.ts";

function atMost(
  scenario: string,
  name: string,
  value: number,
  limit: number,
  detail: string,
): Gate {
  return {
    scenario,
    name,
    target: `≤ ${limit} ms`,
    measured: `${ms(value)} ${detail}`,
    pass: Number.isFinite(value) && value <= limit,
  };
}

/* S6 cold opens and S7 switches, from the phase 3 spec */
export function switchingGates(results: Results): Gate[] {
  const { cold, open, preload } = results;
  const runs = `(median of ${cold.runs})`;

  return [
    atMost(
      "S6",
      "Cold open → first painted rows, with snapshot",
      percentile(cold.withSnapshotMs, 0.5),
      400,
      runs,
    ),
    atMost(
      "S6",
      "Cold open → first painted rows, without snapshot",
      percentile(cold.withoutSnapshotMs, 0.5),
      800,
      runs,
    ),
    atMost(
      "S7",
      "Warm switch p95, click at frame start → painted",
      percentile(open.warmFrameMs, 0.95),
      16,
      `(${open.warmFrameMs.length} switches)`,
    ),
    atMost(
      "S7",
      `Preloaded switch p95 (hover ${preload.dwellMs} ms, then click)`,
      percentile(preload.preloadedMs, 0.95),
      50,
      `(${preload.preloadedMs.length} switches)`,
    ),
  ];
}
