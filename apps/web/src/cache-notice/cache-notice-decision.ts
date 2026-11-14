import type { Harness } from "../contract/agent/harness-contract.ts";
import { cacheLifetimeMs } from "./cache-lifetime.ts";

/* below this, mostly the agent's own prompt */
export const NOTICE_MIN_TOKENS = 50_000;

export type CacheNotice = { idleMs: number; tokens: number };

export type CacheNoticeFacts = {
  harness: Harness;
  /* absent: the chat never ran */
  lastModelAt: string | undefined;
  /* absent: size unknown */
  contextTokens: number | undefined;
  now: number;
  /* the lastModelAt the person already waved away */
  dismissedFor: string | null;
};

export function cacheNoticeFor(facts: CacheNoticeFacts): CacheNotice | null {
  const lifetime = cacheLifetimeMs(facts.harness);

  if (
    lifetime === null ||
    facts.lastModelAt === undefined ||
    facts.contextTokens === undefined ||
    facts.dismissedFor === facts.lastModelAt ||
    facts.contextTokens < NOTICE_MIN_TOKENS
  ) {
    return null;
  }

  const last = Date.parse(facts.lastModelAt);

  if (!Number.isFinite(last)) {
    return null;
  }

  const idleMs = facts.now - last;

  return idleMs >= lifetime ? { idleMs, tokens: facts.contextTokens } : null;
}
