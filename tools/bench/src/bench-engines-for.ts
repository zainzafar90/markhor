import { ENGINES, type Engine } from "./bench-engine.ts";
import { NO_BROWSER_GROUPS, type Group } from "./bench-groups.ts";

/* S9/S10 Chromium only; S19, S20, S26 browserless */
export function enginesFor(
  groups: readonly Group[],
  chosen: readonly Engine[] | null,
): readonly Engine[] {
  if (groups.every((group) => NO_BROWSER_GROUPS.includes(group))) {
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
