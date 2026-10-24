const BASE_DELAY_MS = 1_000;
const MAX_DELAY_MS = 30_000;

/* attempt 0 waits 1 s, then 2, 4, … capped at 30 s */
export function backoffDelayMs(attempt: number): number {
  return Math.min(BASE_DELAY_MS * 2 ** Math.max(0, attempt), MAX_DELAY_MS);
}
