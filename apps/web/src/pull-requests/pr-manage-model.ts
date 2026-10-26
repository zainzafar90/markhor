import type { PrState } from "../contract/git-status-contract.ts";
import type { PrCheck } from "../contract/pull-request-checks-contract.ts";
import type { ErrorCode } from "../contract/reply-contract.ts";

export type ManageAction = "ready" | "draft" | "close" | "reopen";

export function manageActions(state: PrState): ManageAction[] {
  switch (state) {
    case "open": {
      return ["draft", "close"];
    }
    case "draft": {
      return ["ready", "close"];
    }
    case "closed": {
      return ["reopen"];
    }
    case "merged": {
      return [];
    }
  }
}

export type EditChanges = { title: string | null; body: string | null };

/* null leaves a field as it is on the host */
export function editChanges(
  header: { title: string; body: string },
  title: string,
  body: string,
): EditChanges {
  return {
    title: title === header.title ? null : title,
    body: body === header.body ? null : body,
  };
}

export function editProblem(title: string): string | null {
  return title.trim() === "" ? "The title can't be empty." : null;
}

export function rerunnableFailing(checks: readonly PrCheck[]): number {
  return checks.filter((check) => check.state === "failing" && check.rerunnable).length;
}

export const MERGE_ELSEWHERE = "Merge from the chat that owns this pull request.";

export type MergeFacts = {
  state: PrState;
  online: boolean;
  envLabel: string;
  /* the number of the PR the chat's branch has */
  chatPrNumber: number | null;
  number: number;
};

/* null means Merge may show enabled */
export function mergeBlock(facts: MergeFacts): string | null {
  if (facts.chatPrNumber !== facts.number) {
    return MERGE_ELSEWHERE;
  }

  if (!facts.online) {
    return `${facts.envLabel} is offline.`;
  }

  if (facts.state === "draft") {
    return "The pull request is a draft.";
  }

  return facts.state === "open" ? null : "Only an open pull request can be merged.";
}

/* the user must look at the PR again before merging */
export function staleMergeCode(code: ErrorCode | null): boolean {
  return code === "pr_head_moved" || code === "pr_not_found";
}
