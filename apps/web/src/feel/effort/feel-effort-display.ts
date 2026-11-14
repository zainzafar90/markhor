import { createEnumSetting } from "../feel-enum-setting.ts";

export const EFFORT_DISPLAYS = ["gauge", "label", "bars"] as const;

export type EffortDisplay = (typeof EFFORT_DISPLAYS)[number];

export const effortDisplaySetting = createEnumSetting(
  "markhor.effort-display",
  EFFORT_DISPLAYS,
  "label",
);

/* bars lit, of five */
export function litBars(level: number): number {
  return Math.min(5, Math.max(0, Math.round(level)));
}
