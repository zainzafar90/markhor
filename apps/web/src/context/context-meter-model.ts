import type {
  CompactionCounts,
  CompactTrigger,
  ContextFill,
} from "../contract/conversation/context-contract.ts";

export type ContextLevel = "ok" | "high" | "full";

/* unknown is never shown as zero */
export type ContextMeter =
  | { kind: "unknown" }
  | { kind: "used"; used: number }
  | { kind: "filled"; used: number; window: number; percent: number; level: ContextLevel };

const HIGH_PERCENT = 75;
const FULL_PERCENT = 90;

export function contextMeter(fill: ContextFill | null): ContextMeter {
  if (fill === null) {
    return { kind: "unknown" };
  }

  if (fill.window_tokens === null) {
    return { kind: "used", used: fill.used_tokens };
  }

  const percent = Math.min(100, Math.round((fill.used_tokens / fill.window_tokens) * 100));

  return {
    kind: "filled",
    used: fill.used_tokens,
    window: fill.window_tokens,
    percent,
    level: contextLevel(percent),
  };
}

function contextLevel(percent: number): ContextLevel {
  if (percent >= FULL_PERCENT) {
    return "full";
  }

  return percent >= HIGH_PERCENT ? "high" : "ok";
}

/* 950, 1.2K, 124K, 1M, 1.3M */
export function formatTokens(count: number): string {
  if (count < 1_000) {
    return String(count);
  }

  if (count < 10_000) {
    return `${trimmed(count / 1_000)}K`;
  }

  if (count < 1_000_000) {
    return `${Math.round(count / 1_000)}K`;
  }

  return `${trimmed(count / 1_000_000)}M`;
}

function trimmed(value: number): string {
  return value.toFixed(1).replace(/\.0$/, "");
}

export function meterText(meter: ContextMeter): string {
  switch (meter.kind) {
    case "unknown": {
      return "Unknown";
    }
    case "used": {
      return `${formatTokens(meter.used)} used`;
    }
    case "filled": {
      return `${meter.percent}% · ${formatTokens(meter.used)} / ${formatTokens(meter.window)}`;
    }
  }
}

export const IDLE_COMPACTED = "Context compacted before sending";

export function compactionText(
  counts: CompactionCounts,
  trigger: CompactTrigger | undefined = undefined,
): string {
  const { before_tokens: before, after_tokens: after } = counts;
  const title = trigger === "idle" ? IDLE_COMPACTED : "Context compacted";

  if (before !== null && after !== null) {
    return `${title} · ${formatTokens(before)} → ${formatTokens(after)}`;
  }

  if (before !== null) {
    return `${title} · was ${formatTokens(before)}`;
  }

  if (after !== null) {
    return `${title} · now ${formatTokens(after)}`;
  }

  return title;
}
