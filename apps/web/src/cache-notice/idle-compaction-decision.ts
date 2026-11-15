import type { Harness } from "../contract/agent/harness-contract.ts";
import {
  IDLE_COMPACT_MIN_TOKENS,
  type IdleCompactionMode,
} from "../contract/cache/idle-compaction-contract.ts";
import { formatTokens } from "../context/context-meter-model.ts";
import type { CacheNotice } from "./cache-notice-decision.ts";
import { idleLabel } from "./cache-notice-text.ts";

/* same rule as the server's idle_compaction_tokens */
export function compactsBeforeSending(
  mode: IdleCompactionMode | undefined,
  harness: Harness,
  notice: CacheNotice,
): boolean {
  return mode === "on_return" && harness === "claude" && notice.tokens >= IDLE_COMPACT_MIN_TOKENS;
}

export function idleCompactionText(notice: CacheNotice): string {
  return `Idle ${idleLabel(notice.idleMs)} · will compact about ${formatTokens(notice.tokens)} tokens before sending`;
}

/* chats whose next send skips the compaction */
const SKIP_ONCE = new Set<string>();

export function skipIdleCompactionOnce(chatId: string): void {
  SKIP_ONCE.add(chatId);
}

/* true once per request */
export function takeSkipIdleCompaction(chatId: string): boolean {
  return SKIP_ONCE.delete(chatId);
}
