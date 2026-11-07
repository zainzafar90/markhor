import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { headerShip, type ShipActionId } from "../git/ship-actions.ts";
import type { GitBar } from "../git/use-git-status.ts";

export type ShipStep =
  | { kind: "commit" }
  | { kind: "push" }
  | { kind: "create_pr" }
  | { kind: "open_pr"; number: number };

const STEP_ACTION: Record<ShipStep["kind"], ShipActionId | null> = {
  commit: "commit",
  push: "push",
  create_pr: "pr",
  open_pr: null,
};

export function stepActionId(step: ShipStep): ShipActionId | null {
  return STEP_ACTION[step.kind];
}

/* PR unread until slow refresh answers */
function prStep(status: GitStatusReply): ShipStep | null {
  const { pr } = status;

  if (pr !== null && pr.state === "merged") {
    return null;
  }

  if (pr !== null && pr.state !== "closed") {
    return { kind: "open_pr", number: pr.number };
  }

  const unread = status.fetch === "not_run" || status.pr_unavailable !== null;
  const pushed = status.remote !== null && status.upstream !== null && status.unpushed === 0;
  const onWorkBranch = status.branch !== null && status.branch !== status.base_branch;

  return !unread && pushed && onWorkBranch ? { kind: "create_pr" } : null;
}

export function nextShipStep(bar: GitBar): ShipStep | null {
  const { status } = bar;

  if (status === null || status.detached || status.no_commits) {
    return null;
  }

  const ship = headerShip(status);

  if (ship.commit) {
    return { kind: "commit" };
  }

  return ship.push ? { kind: "push" } : prStep(status);
}
