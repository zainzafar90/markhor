import { createEnumSetting } from "./feel-enum-setting.ts";
import {
  DEFAULT_CONTRAST_LEVEL,
  MAX_CONTRAST_LEVEL,
  MIN_CONTRAST_LEVEL,
} from "./feel-contrast-adjust.ts";

export const CONTRAST_STEP = 10;

const LEVELS = Array.from(
  { length: (MAX_CONTRAST_LEVEL - MIN_CONTRAST_LEVEL) / CONTRAST_STEP + 1 },
  (_, index) => String(MIN_CONTRAST_LEVEL + index * CONTRAST_STEP),
);

export const contrastSetting = createEnumSetting(
  "markhor.contrast",
  LEVELS,
  String(DEFAULT_CONTRAST_LEVEL),
);

export function contrastLevel(): number {
  return Number(contrastSetting.get());
}

export function saveContrastLevel(level: number): boolean {
  return contrastSetting.set(String(level));
}
