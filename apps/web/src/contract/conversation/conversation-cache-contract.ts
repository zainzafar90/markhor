import type { Reader } from "../contract-reader.ts";

/* both absent: the chat never ran, or an older server */
export type SummaryCache = {
  /* the last run's end, RFC 3339 */
  last_model_at?: string;
  /* context size at that time */
  context_tokens?: number;
};

export function readSummaryCache(summary: Reader): SummaryCache {
  return {
    ...(summary.raw("last_model_at") === undefined
      ? {}
      : { last_model_at: summary.str("last_model_at") }),
    ...(summary.raw("context_tokens") === undefined
      ? {}
      : { context_tokens: summary.uint("context_tokens") }),
  };
}
