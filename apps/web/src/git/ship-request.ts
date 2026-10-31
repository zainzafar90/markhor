import type { GitActionRequest, MergeMethod } from "../contract/git/git-action-contract.ts";
import type { PrSummary } from "../contract/git/git-status-contract.ts";
import type { PublishBody } from "../contract/git/git-contract.ts";

/* publish keeps its own route and reply */
export type ShipRequest = GitActionRequest | { action: "publish"; body: PublishBody };

export type ConfirmWay = "confirmed" | "branch_off";

/* the same request, with the user's answer to a confirm_required */
export function withAnswer(request: ShipRequest, way: ConfirmWay): ShipRequest {
  const answer = way === "confirmed" ? { confirmed: true } : { branch_off: true };

  switch (request.action) {
    case "commit": {
      return { action: "commit", body: { ...request.body, ...answer } };
    }
    case "push": {
      return { action: "push", body: { ...request.body, ...answer } };
    }
    case "merge": {
      return { action: "merge", body: { ...request.body, confirmed: true } };
    }
    case "publish": {
      return { action: "publish", body: { ...request.body, confirmed: true } };
    }
    default: {
      return request;
    }
  }
}

/* pins the merge to the shown PR */
export function mergeRequest(pr: PrSummary, method: MergeMethod): ShipRequest | null {
  if (pr.head === null) {
    return null;
  }

  return {
    action: "merge",
    body: { confirmed: false, method, pr_number: pr.number, head: pr.head },
  };
}

/* only commit and push can branch off instead of asking again */
export function canBranchOff(request: ShipRequest): boolean {
  return request.action === "commit" || request.action === "push";
}

export function runningLabel(request: ShipRequest): string {
  switch (request.action) {
    case "commit": {
      return "Committing…";
    }
    case "push": {
      return "Pushing…";
    }
    case "pr": {
      return "Opening the PR…";
    }
    case "merge": {
      return "Merging…";
    }
    case "publish": {
      return "Publishing…";
    }
    case "switch": {
      return "Switching…";
    }
    case "branch": {
      return "Creating the branch…";
    }
  }
}

export type DoneFacts = {
  done: boolean;
  branch: string | null;
  prNumber: number | null;
  queued?: boolean;
};

export function doneLabel(action: ShipRequest["action"], facts: DoneFacts): string {
  const pr = facts.prNumber === null ? "the PR" : `PR #${facts.prNumber}`;

  switch (action) {
    case "commit": {
      return facts.done ? "Committed." : "Nothing to commit.";
    }
    case "push": {
      return facts.done ? "Pushed." : "Nothing to push.";
    }
    case "pr": {
      return facts.done ? `Opened ${pr}.` : `${pr} is already open.`;
    }
    case "merge": {
      if (facts.queued) {
        return `Queued to merge ${pr}.`;
      }

      return facts.done ? `Merged ${pr}.` : `${pr} is already merged.`;
    }
    case "publish": {
      return "Published.";
    }
    case "switch": {
      return facts.done
        ? `Switched to ${facts.branch ?? "the branch"}.`
        : "Already on that branch.";
    }
    case "branch": {
      return `Created ${facts.branch ?? "the branch"}.`;
    }
  }
}
