import type { Harness } from "../contract/agent/harness-contract.ts";

const MINUTE = 60_000;

/* plan-dependent: 5 min key, 1 h subscription */
const LIFETIME_MS: Partial<Record<Harness, number>> = {
  claude: 5 * MINUTE,
};

/* null: lifetime unknown, so no notice */
export function cacheLifetimeMs(harness: Harness): number | null {
  return LIFETIME_MS[harness] ?? null;
}
