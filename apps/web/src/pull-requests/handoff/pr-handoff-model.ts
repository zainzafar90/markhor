import type { PrDetail } from "../../contract/git/pull-request-detail-contract.ts";
import type { PrSection } from "../../contract/git/pull-request-facts-contract.ts";
import { buildAddressReview, unresolvedThreads } from "./pr-handoff-address-review.ts";
import type { HandoffKind } from "./pr-handoff-block.ts";
import { buildFixChecks, failingChecks } from "./pr-handoff-fix-checks.ts";
import { buildResolveConflicts } from "./pr-handoff-resolve-conflicts.ts";

export type HandoffOffer = {
  kind: HandoffKind;
  label: string;
  build(): string;
};

function offerFixChecks(detail: PrDetail): HandoffOffer[] {
  if (detail.checks.state !== "ready") {
    return [];
  }

  const { checks } = detail.checks.data;
  const failing = failingChecks(checks).length;

  return failing === 0
    ? []
    : [
        {
          kind: "fix-checks",
          label: `Fix failing checks (${failing})`,
          build: () => buildFixChecks(detail.header, checks),
        },
      ];
}

function offerAddressReview(detail: PrDetail): HandoffOffer[] {
  if (detail.conversation.state !== "ready") {
    return [];
  }

  const { threads } = detail.conversation.data;
  const open = unresolvedThreads(threads).length;

  return open === 0
    ? []
    : [
        {
          kind: "address-review",
          label: `Address review (${open})`,
          build: () => buildAddressReview(detail.header, threads),
        },
      ];
}

function offerConflicts(detail: PrDetail): HandoffOffer[] {
  return detail.header.mergeable === "conflicting"
    ? [
        {
          kind: "resolve-conflicts",
          label: "Resolve conflicts",
          build: () => buildResolveConflicts(detail.header),
        },
      ]
    : [];
}

/* only what applies; a failed or unknown read offers nothing */
export function handoffOffers(detail: PrDetail): HandoffOffer[] {
  const { state } = detail.header;

  if (state === "merged" || state === "closed") {
    return [];
  }

  return [...offerFixChecks(detail), ...offerAddressReview(detail), ...offerConflicts(detail)];
}

function loggedOut(section: PrSection<unknown>): boolean {
  return section.state === "failed" && section.data.class === "gh_logged_out";
}

export function signedOutNote(detail: PrDetail, envLabel: string): string | null {
  const out = [detail.checks, detail.conversation, detail.files].some(loggedOut);

  return out
    ? `gh is not signed in on ${envLabel}; the agent cannot read the PR until it is.`
    : null;
}
