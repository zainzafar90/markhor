import type { PrCheck, PrCheckState } from "../../contract/git/pull-request-checks-contract.ts";

const RANK: Record<PrCheckState, number> = {
  failing: 0,
  pending: 1,
  passing: 2,
  skipped: 2,
  cancelled: 2,
};

export function orderChecks(checks: readonly PrCheck[]): PrCheck[] {
  return checks.toSorted((a, b) => RANK[a.state] - RANK[b.state]);
}

export function requiredText(required: boolean | null): string {
  if (required === null) {
    return "required: unknown";
  }

  return required ? "required" : "not required";
}

const SUMMARY_ORDER: PrCheckState[] = ["failing", "pending", "passing", "skipped", "cancelled"];

export function checkSummaryLine(checks: readonly PrCheck[]): string {
  if (checks.length === 0) {
    return "No checks reported";
  }

  return SUMMARY_ORDER.map((state) => [state, checks.filter((each) => each.state === state).length])
    .filter(([, count]) => count !== 0)
    .map(([state, count]) => `${count} ${state}`)
    .join(", ");
}
