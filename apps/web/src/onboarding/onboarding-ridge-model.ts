import type { Step } from "./onboarding-steps.ts";

export const RIDGE_WIDTH = 1440;
export const RIDGE_HEIGHT = 200;

type Point = readonly [x: number, y: number];

const RIDGE: readonly Point[] = [
  [0, 178],
  [96, 166],
  [210, 184],
  [318, 130],
  [420, 150],
  [530, 92],
  [640, 116],
  [752, 62],
  [860, 92],
  [1004, 44],
  [1086, 72],
  [1180, 14],
  [1288, 82],
  [1362, 66],
  [1440, 122],
];

/* the dips a climber rests in; the last is the summit */
const LEDGES = [210, 420, 640, 860, 1180];

export const RIDGE_LINE = `M${RIDGE.map(([x, y]) => `${x} ${y}`).join("L")}`;
export const RIDGE_LAND = `${RIDGE_LINE}V${RIDGE_HEIGHT}H0Z`;

/* height of the ridge at x */
export function ridgeY(x: number): number {
  const right = RIDGE.findIndex((point) => point[0] >= x);

  if (right <= 0) {
    return RIDGE[0]?.[1] ?? 0;
  }

  const [x0, y0] = RIDGE[right - 1] ?? [0, 0];
  const [x1, y1] = RIDGE[right] ?? [0, 0];

  return y0 + ((y1 - y0) * (x - x0)) / (x1 - x0);
}

/* a shorter setup still starts low and ends on top */
export function ledgesFor(steps: readonly Step[]): number[] {
  const last = Math.max(1, steps.length - 1);

  return steps.map((_, index) => LEDGES[Math.round((index * (LEDGES.length - 1)) / last)] ?? 0);
}

export function easeInOut(t: number): number {
  return t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2;
}
