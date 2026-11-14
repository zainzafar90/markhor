import { formatTokens } from "../context/context-meter-model.ts";
import type { CacheNotice } from "./cache-notice-decision.ts";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

export function idleLabel(idleMs: number): string {
  if (idleMs < HOUR) {
    return `${Math.max(1, Math.floor(idleMs / MINUTE))} min`;
  }

  if (idleMs < 2 * DAY) {
    return `${Math.floor(idleMs / HOUR)} h`;
  }

  return `${Math.floor(idleMs / DAY)} days`;
}

/* a read, not a price: no money claim */
export function cacheNoticeText(notice: CacheNotice): string {
  return `This chat has been idle for ${idleLabel(notice.idleMs)}. The next message may re-read about ${formatTokens(notice.tokens)} tokens of context.`;
}
