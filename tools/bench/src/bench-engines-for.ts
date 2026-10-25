import { ENGINES, type Engine } from "./bench-engine.ts";
import type { Group } from "./bench-options.ts";

/* S9 and S10 drive Chromium only; S19 and S26 drive no browser, so one lane is enough */
export function enginesFor(
  groups: readonly Group[],
  chosen: readonly Engine[] | null,
): readonly Engine[] {
  if (
    groups.every(
      (group) => group === "checkpoints" || group === "turn-diffs" || group === "project-search",
    )
  ) {
    return chosen ?? ["chromium"];
  }

  if (!groups.includes("input")) {
    return chosen ?? ENGINES;
  }

  if (chosen !== null && chosen.includes("webkit")) {
    throw new Error("--group input runs on Chromium only");
  }

  return ["chromium"];
}
