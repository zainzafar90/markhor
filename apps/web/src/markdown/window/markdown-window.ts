/* top-level blocks drawn before the reader scrolls */
export const FIRST_BLOCKS = 30;

export const STEP_BLOCKS = 30;

/* streaming replies stay whole */
export function firstRevealed(streaming: boolean): number {
  return streaming ? Number.POSITIVE_INFINITY : FIRST_BLOCKS;
}

export function nextRevealed(revealed: number, total: number): number {
  return revealed >= total ? revealed : Math.min(revealed + STEP_BLOCKS, total);
}

export function hasHidden(revealed: number, total: number): boolean {
  return revealed < total;
}
