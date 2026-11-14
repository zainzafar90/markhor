import type { Harness } from "../contract/agent/harness-contract.ts";

const MINUTE = 60_000;

/* subscription cache is 1 h; T3 uses 70 */
const LIFETIME_MS: Partial<Record<Harness, number>> = {
  claude: 70 * MINUTE,
};

/* null: lifetime unknown, so no notice */
export function cacheLifetimeMs(harness: Harness): number | null {
  return LIFETIME_MS[harness] ?? null;
}
