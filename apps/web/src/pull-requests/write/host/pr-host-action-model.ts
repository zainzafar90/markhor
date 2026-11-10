import type { PrState } from "../../../contract/git/git-status-contract.ts";
import type { PrHostActionKind } from "../../../contract/git/pull-request-write-contract.ts";

export type HostAction = {
  kind: PrHostActionKind;
  label: string;
  done: string;
  /* set means the click asks first */
  confirm: string | null;
};

const UPDATE: HostAction = {
  kind: "update_branch",
  label: "Update branch",
  done: "Branch updated from the base branch.",
  confirm: null,
};

const APPROVE: HostAction = {
  kind: "approve_workflows",
  label: "Approve workflow runs",
  done: "Approved the waiting workflow runs.",
  confirm: null,
};

function deleteBranch(number: number): HostAction {
  return {
    kind: "delete_branch",
    label: "Delete branch",
    done: "Deleted the branch on GitHub.",
    confirm: `Delete the branch of pull request #${number} on GitHub? Your local copy stays.`,
  };
}

function revert(number: number): HostAction {
  return {
    kind: "revert",
    label: "Revert",
    done: "Opened a pull request that reverts this one.",
    confirm: `Open a new pull request on GitHub that reverts #${number}?`,
  };
}

/* none runs by itself; each is one click */
export function hostActions(state: PrState, number: number): HostAction[] {
  switch (state) {
    case "open":
    case "draft": {
      return [UPDATE, APPROVE];
    }
    case "merged": {
      return [deleteBranch(number), revert(number)];
    }
    case "closed": {
      return [];
    }
  }
}
