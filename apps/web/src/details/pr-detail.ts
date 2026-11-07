import type { PrSummary } from "../contract/git/git-status-contract.ts";

export type PrDetail = { text: string; tone: "good" | "bad" | "wait" | "plain" };

const CHECKS: Record<string, PrDetail["tone"]> = {
  passing: "good",
  failing: "bad",
  pending: "wait",
};

/* dot colour says checks; null when nothing */
export function prDetail(pr: PrSummary): PrDetail | null {
  const parts: string[] = [];

  if (pr.state !== null && pr.state !== "open") {
    parts.push(pr.state);
  }

  const checks = pr.checks === null ? undefined : CHECKS[pr.checks];

  if (checks !== undefined && pr.checks !== null) {
    parts.push(pr.checks);
  }

  return parts.length === 0 ? null : { text: parts.join(" · "), tone: checks ?? "plain" };
}
