import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";
import { assemble, branchLine, prLines, readFullPr } from "./pr-handoff-message.ts";

export function buildResolveConflicts(header: PrHeader): string {
  const head = [
    "This pull request conflicts with its base branch. Resolve the conflicts.",
    ...prLines(header),
    branchLine(header),
  ];

  return assemble(
    "resolve-conflicts",
    head,
    [],
    [
      "Bring the base branch into the head branch (merge or rebase), fix the conflicts, then run the tests. Do not force-push.",
      readFullPr(header),
    ],
  );
}
