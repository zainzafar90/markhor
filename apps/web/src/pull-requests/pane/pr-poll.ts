import type { PrChecks } from "../../contract/git/pull-request-checks-contract.ts";

const PENDING_POLL_MS = 15_000;

/* false stops polling when nothing is pending */
export function checksPollMs(checks: PrChecks | undefined): number | false {
  const pending = checks?.checks.some((each) => each.state === "pending") ?? false;

  return pending ? PENDING_POLL_MS : false;
}

export function headMoved(bound: string | null, live: string): boolean {
  return bound !== null && bound !== live;
}

/* any section may see a push first */
export function seenHeadMoved(bound: string | null, seen: readonly (string | null)[]): boolean {
  return seen.some((head) => head !== null && headMoved(bound, head));
}

/* checks and files never mix two heads */
export function sectionIsStale(sectionHead: string, boundHead: string): boolean {
  return sectionHead !== boundHead;
}
