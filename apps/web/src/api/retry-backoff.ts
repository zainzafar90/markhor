const BASE_DELAY_MS = 1_000;
const MAX_DELAY_MS = 30_000;

/* doubles from the base, capped at 30 s */
export function backoffDelayMs(attempt: number, baseMs: number = BASE_DELAY_MS): number {
  return Math.min(baseMs * 2 ** Math.max(0, attempt), MAX_DELAY_MS);
}
