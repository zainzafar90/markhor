import { RIDGE_CREST, RIDGE_SUMMIT_X } from "./onboarding-ridge-crest.ts";
import type { Step } from "./onboarding-steps.ts";

export const RIDGE_WIDTH = 2400;
export const RIDGE_HEIGHT = 800;

const CREST_STEP = RIDGE_WIDTH / (RIDGE_CREST.length - 1);

/* where a climber rests; the last is the summit */
const LEDGES = [220, 820, 1320, 1660, RIDGE_SUMMIT_X];

/* height of the crest at x */
export function ridgeY(x: number): number {
  const at = Math.min(RIDGE_CREST.length - 1.001, Math.max(0, x / CREST_STEP));
  const left = Math.floor(at);
  const a = RIDGE_CREST[left] ?? 0;
  const b = RIDGE_CREST[left + 1] ?? a;

  return a + (b - a) * (at - left);
}

/* a shorter setup still starts low and ends on top */
export function ledgesFor(steps: readonly Step[]): number[] {
  const last = Math.max(1, steps.length - 1);

  return steps.map((_, index) => LEDGES[Math.round((index * (LEDGES.length - 1)) / last)] ?? 0);
}

export function easeInOut(t: number): number {
  return t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2;
}
