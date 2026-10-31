import { readExact, type Reader } from "../contract-reader.ts";

/* null: the agent did not report it */
export type TokenCounts = {
  uncached_input_tokens: number;
  cache_read_tokens: number | null;
  cache_write_tokens: number | null;
  cache_write_5m_tokens: number | null;
  cache_write_1h_tokens: number | null;
  output_tokens: number;
  reported_cost_usd: number | null;
};

export const USAGE_SCOPES = ["self_only", "tree"] as const;

export const USAGE_COMPLETENESS = ["complete", "children_unknown"] as const;

export type ModelUsage = { model: string; run: TokenCounts | null; session: TokenCounts | null };

/* sum run, never session: session is cumulative */
export type Usage = {
  scope: (typeof USAGE_SCOPES)[number];
  completeness: (typeof USAGE_COMPLETENESS)[number];
  run: TokenCounts | null;
  session: TokenCounts | null;
  models: ModelUsage[];
};

export function readCounts(value: unknown, path: string): TokenCounts {
  const counts = readExact(value, path, [
    "uncached_input_tokens",
    "cache_read_tokens",
    "cache_write_tokens",
    "cache_write_5m_tokens",
    "cache_write_1h_tokens",
    "output_tokens",
    "reported_cost_usd",
  ]);

  return {
    uncached_input_tokens: counts.uint("uncached_input_tokens"),
    cache_read_tokens: counts.nullableUint("cache_read_tokens"),
    cache_write_tokens: counts.nullableUint("cache_write_tokens"),
    cache_write_5m_tokens: counts.nullableUint("cache_write_5m_tokens"),
    cache_write_1h_tokens: counts.nullableUint("cache_write_1h_tokens"),
    output_tokens: counts.uint("output_tokens"),
    reported_cost_usd: counts.nullableNumber("reported_cost_usd"),
  };
}

function nullableCounts(reader: Reader, key: string): TokenCounts | null {
  const value = reader.raw(key);

  return value === null ? null : readCounts(value, `${reader.path}.${key}`);
}

function readModel(value: unknown, path: string): ModelUsage {
  const model = readExact(value, path, ["model", "run", "session"]);

  return {
    model: model.str("model"),
    run: nullableCounts(model, "run"),
    session: nullableCounts(model, "session"),
  };
}

export function readUsage(value: unknown, path: string): Usage {
  const usage = readExact(value, path, ["scope", "completeness", "run", "session", "models"]);

  return {
    scope: usage.oneOf("scope", USAGE_SCOPES),
    completeness: usage.oneOf("completeness", USAGE_COMPLETENESS),
    run: nullableCounts(usage, "run"),
    session: nullableCounts(usage, "session"),
    models: usage.list("models").map((item, index) => readModel(item, `${path}.models[${index}]`)),
  };
}
