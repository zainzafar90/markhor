import { DEFAULT_EFFORT } from "../../contract/agent/agent-controls-contract.ts";
import { effortOptions, type EffortChoices } from "../../controls/effort-choices.ts";
import { effortName } from "./model-picker-effort-names.ts";

/* null: only Default, or nothing has loaded */
export function effortLevels(choices: EffortChoices, current: string): string[] | null {
  const options = effortOptions(choices, current);

  return options.length > 1 ? options : null;
}

/* trigger names a level whenever one is saved */
export function effortOnTrigger(current: string): string | null {
  return current === DEFAULT_EFFORT ? null : effortName(current);
}

/* names Default when the agent offers levels; null: none to pick */
export function effortWord(current: string, levels: readonly string[] | null): string | null {
  const set = effortOnTrigger(current);

  if (set !== null) {
    return set;
  }

  return levels === null ? null : effortName(DEFAULT_EFFORT);
}

const RANKS = ["minimal", "low", "medium", "high", "xhigh", "max"];
const GAUGE_TOP = 5;

/* matches --slider-inset: the thumb's centre at each end */
export const SLIDER_INSET = 19;

/* nearest stop to x; drags clamp at ends */
export function stopAt(x: number, width: number, stops: number): number {
  const run = Math.max(1, width - SLIDER_INSET * 2);
  const stop = Math.round(((x - SLIDER_INSET) / run) * (stops - 1));

  return Math.min(stops - 1, Math.max(0, stop));
}

/* above max fills the gauge; unknown sits mid */
export function effortLevel(effort: string, levels: readonly string[] = []): number {
  const rank = RANKS.indexOf(effort);

  if (rank >= 0) {
    return Math.max(1, rank);
  }

  return levels.includes("max") && levels.indexOf(effort) > levels.indexOf("max") ? GAUGE_TOP : 3;
}
