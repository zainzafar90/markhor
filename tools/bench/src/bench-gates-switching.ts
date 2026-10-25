import { timing, type Gate } from "./bench-gate-builders.ts";
import type { Results } from "./bench-gates.ts";
import { percentile } from "./bench-stats.ts";

/* S6 cold opens and S7 switches, from the phase 3 spec */
export function switchingGates(results: Results): Gate[] {
  const { cold, open, preload } = results;
  const runs = `(median of ${cold.runs})`;

  return [
    timing(
      "S6",
      "Cold open → first painted rows, with snapshot",
      percentile(cold.withSnapshotMs, 0.5),
      400,
      runs,
    ),
    timing(
      "S6",
      "Cold open → first painted rows, without snapshot",
      percentile(cold.withoutSnapshotMs, 0.5),
      800,
      runs,
    ),
    timing(
      "S7",
      "Warm switch p95, click at frame start → painted",
      percentile(open.warmFrameMs, 0.95),
      16,
      `(${open.warmFrameMs.length} switches)`,
    ),
    timing(
      "S7",
      `Preloaded switch p95 (hover ${preload.dwellMs} ms, then click)`,
      percentile(preload.preloadedMs, 0.95),
      50,
      `(${preload.preloadedMs.length} switches)`,
    ),
  ];
}
