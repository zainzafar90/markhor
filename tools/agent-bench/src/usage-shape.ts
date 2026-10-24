import { isObject, optionalCount, type Json } from "./spec-read.ts";

/* null means unknown, never zero */
export type TokenUsage = {
  uncachedInput: number | null;
  cacheRead: number | null;
  cacheWrite5m: number | null;
  cacheWrite1h: number | null;
  output: number | null;
};

/* legacy and partial are priced as lower bounds */
export type UsageShape = "explicit" | "partial" | "legacy";

export const NO_USAGE: TokenUsage = {
  uncachedInput: 0,
  cacheRead: 0,
  cacheWrite5m: 0,
  cacheWrite1h: 0,
  output: 0,
};

export const UNKNOWN_USAGE: TokenUsage = {
  uncachedInput: null,
  cacheRead: null,
  cacheWrite5m: null,
  cacheWrite1h: null,
  output: null,
};

function explicitUsage(counts: Json): { usage: TokenUsage; split: boolean } {
  const write5m = optionalCount(counts, "cache_write_5m_tokens");
  const write1h = optionalCount(counts, "cache_write_1h_tokens");
  const writeTotal = optionalCount(counts, "cache_write_tokens");
  const split = write5m !== null && write1h !== null;
  const base = {
    uncachedInput: optionalCount(counts, "uncached_input_tokens"),
    cacheRead: optionalCount(counts, "cache_read_tokens"),
    output: optionalCount(counts, "output_tokens"),
  };

  if (split) {
    return { usage: { ...base, cacheWrite5m: write5m, cacheWrite1h: write1h }, split };
  }

  /* unsplit writes priced as 5 m: lower bound */
  const cacheWrite1h = writeTotal === null ? null : 0;

  return { usage: { ...base, cacheWrite5m: writeTotal, cacheWrite1h }, split };
}

/* `run` is this run's delta; `session` is never summed */
function recordUsage(data: Json): { usage: TokenUsage; shape: UsageShape } {
  const run = data["run"];

  if (!isObject(run)) {
    return { usage: UNKNOWN_USAGE, shape: "partial" };
  }

  const { usage, split } = explicitUsage(run);
  const complete = data["completeness"] === "complete";

  return { usage, shape: complete && split ? "explicit" : "partial" };
}

/* legacy input: Codex includes cache reads, Claude doesn't */
function legacyUsage(data: Json, harness: string): TokenUsage {
  const input = optionalCount(data, "input_tokens");
  const cacheRead = optionalCount(data, "cache_read_tokens");
  const cacheWrite = optionalCount(data, "cache_write_tokens");
  const output = optionalCount(data, "output_tokens");

  if (harness === "claude" || harness === "fake") {
    return {
      uncachedInput: input,
      cacheRead,
      cacheWrite5m: cacheWrite,
      cacheWrite1h: cacheWrite === null ? null : 0,
      output,
    };
  }

  if (harness === "codex") {
    const uncached = input === null || cacheRead === null ? null : Math.max(0, input - cacheRead);

    return { uncachedInput: uncached, cacheRead, cacheWrite5m: null, cacheWrite1h: null, output };
  }

  return { ...UNKNOWN_USAGE, output };
}

export function parseUsage(data: Json, harness: string): { usage: TokenUsage; shape: UsageShape } {
  if ("run" in data || "completeness" in data) {
    return recordUsage(data);
  }

  return { usage: legacyUsage(data, harness), shape: "legacy" };
}

function addCount(left: number | null, right: number | null): number | null {
  return left === null || right === null ? null : left + right;
}

export function addUsage(left: TokenUsage, right: TokenUsage): TokenUsage {
  return {
    uncachedInput: addCount(left.uncachedInput, right.uncachedInput),
    cacheRead: addCount(left.cacheRead, right.cacheRead),
    cacheWrite5m: addCount(left.cacheWrite5m, right.cacheWrite5m),
    cacheWrite1h: addCount(left.cacheWrite1h, right.cacheWrite1h),
    output: addCount(left.output, right.output),
  };
}

export function isFullyKnown(usage: TokenUsage): boolean {
  return Object.values(usage).every((count) => count !== null);
}
