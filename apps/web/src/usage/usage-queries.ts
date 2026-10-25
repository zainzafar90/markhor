import { keepPreviousData, type UseQueryOptions } from "@tanstack/react-query";

import { failureMessage } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { LimitsReply } from "../contract/usage-limits-contract.ts";
import type { SummaryRange, UsageSummaryReply } from "../contract/usage-summary-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

/* the server re-probes agents every 5 minutes */
const LIMITS_REFRESH_MS = 60_000;
const SUMMARY_REFRESH_MS = 5 * 60_000;

export function usageLimitsQuery(session: AppSession): UseQueryOptions<LimitsReply> {
  return {
    queryKey: [...envRootKey(session.environment.key), "usage-limits"],
    queryFn: async (): Promise<LimitsReply> => {
      const result = await session.api.getUsageLimits();

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    refetchInterval: LIMITS_REFRESH_MS,
  };
}

/* keeps the old table while a range loads */
export function usageSummaryQuery(
  session: AppSession,
  range: SummaryRange,
): UseQueryOptions<UsageSummaryReply> {
  return {
    queryKey: [...envRootKey(session.environment.key), "usage-summary", range],
    queryFn: async (): Promise<UsageSummaryReply> => {
      const result = await session.api.getUsageSummary(range);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    placeholderData: keepPreviousData,
    refetchInterval: SUMMARY_REFRESH_MS,
  };
}
