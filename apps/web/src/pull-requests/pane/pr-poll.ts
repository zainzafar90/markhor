import type { PrChecks } from "../../contract/git/pull-request-checks-contract.ts";

export const PENDING_POLL_MS = 30_000;
export const SETTLED_POLL_MS = 120_000;

export function checksPollMs(checks: PrChecks | undefined): number {
  const pending = checks?.checks.some((each) => each.state === "pending") ?? false;

  return pending ? PENDING_POLL_MS : SETTLED_POLL_MS;
}

export function headMoved(bound: string | null, live: string): boolean {
  return bound !== null && bound !== live;
}

/* any section may be the first to see a push */
export function seenHeadMoved(bound: string | null, seen: readonly (string | null)[]): boolean {
  return seen.some((head) => head !== null && headMoved(bound, head));
}

/* checks and files never mix two heads */
export function sectionIsStale(sectionHead: string, boundHead: string): boolean {
  return sectionHead !== boundHead;
}
