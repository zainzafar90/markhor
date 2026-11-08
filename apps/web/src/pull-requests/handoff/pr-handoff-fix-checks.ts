import type { PrCheck } from "../../contract/git/pull-request-checks-contract.ts";
import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";
import {
  assemble,
  branchLine,
  left,
  MAX_ITEMS,
  prLines,
  readFullPr,
} from "./pr-handoff-message.ts";
import { inlineCode, ownLink } from "./pr-handoff-text.ts";

export function failingChecks(checks: readonly PrCheck[]): PrCheck[] {
  return checks.filter((each) => each.state === "failing");
}

function checkLine(check: PrCheck, prUrl: string): string[] {
  const name = inlineCode(check.name);
  const link = ownLink(check.details_url, prUrl);

  if (link !== null) {
    return [`- ${name}, details: ${link}`];
  }

  return [check.details_url === null ? `- ${name}` : `- ${name}, details on another host (use gh)`];
}

export function buildFixChecks(header: PrHeader, checks: readonly PrCheck[]): string {
  const failing = failingChecks(checks);
  const listed = failing.slice(0, MAX_ITEMS).map((each) => checkLine(each, header.url));
  const extra = failing.length - listed.length;
  const head = [
    "Fix the failing checks on this pull request.",
    ...prLines(header),
    branchLine(header),
    `Head: ${inlineCode(header.head_sha)}`,
    "",
    `Failing checks (${failing.length}):`,
  ];

  return assemble("fix-checks", head, listed, [
    ...(extra > 0 ? [left(extra, "failing check")] : []),
    readFullPr(header),
  ]);
}
