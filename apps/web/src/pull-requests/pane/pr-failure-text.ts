import type { PrFailure, PrFailureClass } from "../../contract/git/pull-request-facts-contract.ts";
import { workspaceErrorCopy, type Failure } from "../../errors/workspace-error-copy.ts";

export type FailureContext = { envLabel: string; now: number };

export function resetText(resetAt: string | null, now: number): string {
  if (resetAt === null) {
    return "reset time unknown";
  }

  const at = Date.parse(resetAt);

  if (Number.isNaN(at)) {
    return "reset time unknown";
  }

  if (at <= now) {
    return "should have reset by now";
  }

  return `resets in ${Math.ceil((at - now) / 60_000)} min`;
}

export function readFailureText(failure: Failure, context: FailureContext): string {
  const copy = workspaceErrorCopy(failure, { envLabel: context.envLabel });

  if (failure.kind === "rejected" && failure.error.error === "gh_rate_limited") {
    return `${copy} (${resetText(failure.error.reset_at ?? null, context.now)})`;
  }

  return copy;
}

type Words = (failure: PrFailure, context: FailureContext) => string;

const WORDS: Record<PrFailureClass, Words> = {
  gh_missing: (_, { envLabel }) => `gh is not installed on ${envLabel}.`,
  gh_logged_out: (_, { envLabel }) => `gh is not signed in on ${envLabel}.`,
  gh_rate_limited: (failure, { envLabel, now }) =>
    `GitHub is rate limiting ${envLabel}; ${resetText(failure.reset_at, now)}.`,
  pr_not_found: () => "the pull request is not on GitHub any more.",
  gh_unreachable: (_, { envLabel }) => `GitHub could not be reached from ${envLabel}.`,
  gh_timeout: () => "GitHub took too long to answer.",
};

export function sectionFailureText(
  label: string,
  failure: PrFailure,
  context: FailureContext,
): string {
  return `${label} couldn't load: ${WORDS[failure.class](failure, context)}`;
}
