import { readExact } from "./contract-reader.ts";

/* null: the agent did not report it */
export type Usage = {
  uncached_input_tokens: number;
  cache_read_tokens: number | null;
  cache_write_tokens: number | null;
  cache_write_5m_tokens: number | null;
  cache_write_1h_tokens: number | null;
  output_tokens: number;
  reported_cost_usd: number | null;
};

export function readUsage(value: unknown, path: string): Usage {
  const usage = readExact(value, path, [
    "uncached_input_tokens",
    "cache_read_tokens",
    "cache_write_tokens",
    "cache_write_5m_tokens",
    "cache_write_1h_tokens",
    "output_tokens",
    "reported_cost_usd",
  ]);

  return {
    uncached_input_tokens: usage.uint("uncached_input_tokens"),
    cache_read_tokens: usage.nullableUint("cache_read_tokens"),
    cache_write_tokens: usage.nullableUint("cache_write_tokens"),
    cache_write_5m_tokens: usage.nullableUint("cache_write_5m_tokens"),
    cache_write_1h_tokens: usage.nullableUint("cache_write_1h_tokens"),
    output_tokens: usage.uint("output_tokens"),
    reported_cost_usd: usage.nullableNumber("reported_cost_usd"),
  };
}
