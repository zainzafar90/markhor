import type { Query, UseQueryOptions } from "@tanstack/react-query";

import { failureMessage, type ApiResult } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { LimitsReply } from "../contract/usage-limits-contract.ts";
import type {
  ChatUsageReply,
  SummaryRange,
  UsageSummaryReply,
} from "../contract/usage-summary-contract.ts";
import { chatUsageKey, envRootKey } from "../environments/env-query-keys.ts";

/* the server re-probes agents every 5 minutes */
const LIMITS_REFRESH_MS = 60_000;
const SUMMARY_REFRESH_MS = 5 * 60_000;

async function value<T>(session: AppSession, call: Promise<ApiResult<T>>): Promise<T> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

export function usageSummaryKey(envKey: string, range: SummaryRange): readonly unknown[] {
  return [...envRootKey(envKey), "usage-summary", range];
}

/* another server's table must never stand in */
export function sameServerPlaceholder<T>(envKey: string) {
  return (previous: T | undefined, query: Query<T> | undefined): T | undefined => {
    const shared = envRootKey(envKey);
    const same = query !== undefined && shared.every((part, at) => query.queryKey[at] === part);

    return same ? previous : undefined;
  };
}

export function usageLimitsQuery(session: AppSession): UseQueryOptions<LimitsReply> {
  return {
    queryKey: [...envRootKey(session.environment.key), "usage-limits"],
    queryFn: () => value(session, session.api.getUsageLimits()),
    refetchInterval: LIMITS_REFRESH_MS,
  };
}

/* keeps the old table while a range loads */
export function usageSummaryQuery(
  session: AppSession,
  range: SummaryRange,
): UseQueryOptions<UsageSummaryReply> {
  return {
    queryKey: usageSummaryKey(session.environment.key, range),
    queryFn: () => value(session, session.api.getUsageSummary(range)),
    placeholderData: sameServerPlaceholder<UsageSummaryReply>(session.environment.key),
    refetchInterval: SUMMARY_REFRESH_MS,
  };
}

/* run events invalidate it; no polling */
export function chatUsageQuery(
  session: AppSession,
  conversationId: string,
): UseQueryOptions<ChatUsageReply> {
  return {
    queryKey: chatUsageKey(session.environment.key, conversationId),
    queryFn: () => value(session, session.api.getChatUsage(conversationId)),
  };
}
