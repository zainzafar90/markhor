import { DEFAULT_EFFORT } from "../../contract/agent-controls-contract.ts";
import { effortOptions, type EffortChoices } from "../../controls/effort-choices.ts";
import { effortName } from "./model-picker-effort-names.ts";

/* null: only Default, or nothing has loaded */
export function effortLevels(choices: EffortChoices, current: string): string[] | null {
  const options = effortOptions(choices, current);

  return options.length > 1 ? options : null;
}

/* the trigger names a level whenever one is saved */
export function effortOnTrigger(current: string): string | null {
  return current === DEFAULT_EFFORT ? null : effortName(current);
}

export const MAX_EFFORT = "max";

const RANKS = ["minimal", "low", "medium", "high", "xhigh", "max"];

/* matches --slider-inset: the thumb's centre at each end */
export const SLIDER_INSET = 19;

/* the stop nearest x; a drag past either end holds there */
export function stopAt(x: number, width: number, stops: number): number {
  const run = Math.max(1, width - SLIDER_INSET * 2);
  const stop = Math.round(((x - SLIDER_INSET) / run) * (stops - 1));

  return Math.min(stops - 1, Math.max(0, stop));
}

/* the gauge's level, out of five; unknown levels sit mid */
export function effortLevel(effort: string): number {
  const rank = RANKS.indexOf(effort);

  return rank < 0 ? 3 : Math.max(1, rank);
}
