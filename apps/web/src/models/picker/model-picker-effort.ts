import { DEFAULT_EFFORT } from "../../contract/agent-controls-contract.ts";
import type { MenuItem } from "../../ui/menu.tsx";
import type { SegmentOption } from "../../ui/segmented.tsx";
import { effortName } from "./model-picker-effort-names.ts";

const EFFORT_PREFIX = "effort:";

/* null: this model has no effort levels, or they have not loaded */
export function effortSegments(items: readonly MenuItem[]): SegmentOption<string>[] | null {
  const levels = items.filter((item) => item.id.startsWith(EFFORT_PREFIX));

  if (levels.length === items.length && levels.length > 1) {
    return levels.map((item) => {
      const value = item.id.slice(EFFORT_PREFIX.length);

      return { value, label: effortName(value, true) };
    });
  }

  return null;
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

/* an unlisted model still shows a saved level, so it can be reset */
export function effortChoices(
  items: readonly MenuItem[],
  current: string,
): SegmentOption<string>[] | null {
  const levels = effortSegments(items);

  if (levels !== null || current === DEFAULT_EFFORT) {
    return levels;
  }

  return [
    { value: DEFAULT_EFFORT, label: effortName(DEFAULT_EFFORT, true) },
    { value: current, label: effortName(current, true) },
  ];
}
