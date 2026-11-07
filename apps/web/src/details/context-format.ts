import type { ContextLevel } from "../context/context-meter-model.ts";

const HIGH_PERCENT = 80;
const FULL_PERCENT = 95;
const ALMOST_MILLION = 999_500;
const HUNDRED_K = 100_000;

function trimmed(value: number): string {
  return value.toFixed(1).replace(/\.0$/, "");
}

/* 999, 12.3k, 98.7k, 120k, 1M, 1.5M */
export function formatTokens(count: number): string {
  if (count < 1_000) {
    return String(count);
  }

  if (count < HUNDRED_K) {
    return `${trimmed(count / 1_000)}k`;
  }

  if (count < ALMOST_MILLION) {
    return `${Math.round(count / 1_000)}k`;
  }

  return `${trimmed(count / 1_000_000)}M`;
}

export function percentUsed(used: number, window: number): { percent: number; label: string } {
  if (used <= 0) {
    return { percent: 0, label: "0% used" };
  }

  const percent = window <= 0 ? 100 : Math.min(100, (used / window) * 100);

  return { percent, label: percent < 1 ? "<1% used" : `${Math.round(percent)}% used` };
}

export function barLevel(percent: number): ContextLevel {
  if (percent >= FULL_PERCENT) {
    return "full";
  }

  return percent >= HIGH_PERCENT ? "high" : "ok";
}
