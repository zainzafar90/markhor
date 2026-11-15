import { CLAUDE_CACHE_LIFETIME_MS } from "../contract/cache/idle-compaction-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";

/* null: lifetime unknown, so no notice */
export function cacheLifetimeMs(harness: Harness): number | null {
  return harness === "claude" ? CLAUDE_CACHE_LIFETIME_MS : null;
}
