import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { readLimitsReply, type LimitsReply } from "../contract/usage-limits-contract.ts";
import {
  readChatUsageReply,
  readUsageSummaryReply,
  type ChatUsageReply,
  type SummaryRange,
  type UsageSummaryReply,
} from "../contract/usage-summary-contract.ts";

export type UsageApi = {
  getUsageLimits(): Promise<ApiResult<LimitsReply>>;
  getUsageSummary(range: SummaryRange): Promise<ApiResult<UsageSummaryReply>>;
  getChatUsage(conversationId: string): Promise<ApiResult<ChatUsageReply>>;
};

export function createHttpUsageApi(call: HttpCall): UsageApi {
  return {
    getUsageLimits: () => call("GET", "/v1/usage/limits", json(readLimitsReply)),
    getUsageSummary: (range) =>
      call("GET", `/v1/usage/summary?range=${range}`, json(readUsageSummaryReply)),
    getChatUsage: (conversationId) =>
      call(
        "GET",
        `/v1/conversations/${encodeURIComponent(conversationId)}/usage`,
        json(readChatUsageReply),
      ),
  };
}
