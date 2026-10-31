import { RIDGE_CREST, RIDGE_SUMMIT_X } from "./onboarding-ridge-crest.ts";
import type { Step } from "./onboarding-steps.ts";

export const RIDGE_WIDTH = 2400;
export const RIDGE_HEIGHT = 800;

const CREST_STEP = RIDGE_WIDTH / (RIDGE_CREST.length - 1);

/* climber rest points; the last is summit */
const LEDGES = [220, 820, 1320, 1490, 1660, RIDGE_SUMMIT_X];

export function ridgeY(x: number): number {
  const at = Math.min(RIDGE_CREST.length - 1.001, Math.max(0, x / CREST_STEP));
  const left = Math.floor(at);
  const a = RIDGE_CREST[left] ?? 0;
  const b = RIDGE_CREST[left + 1] ?? a;

  return a + (b - a) * (at - left);
}

/* short setups still start low, end on top */
export function ledgesFor(steps: readonly Step[]): number[] {
  const last = Math.max(1, steps.length - 1);

  return steps.map((_, index) => LEDGES[Math.round((index * (LEDGES.length - 1)) / last)] ?? 0);
}

export function easeInOut(t: number): number {
  return t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2;
}
