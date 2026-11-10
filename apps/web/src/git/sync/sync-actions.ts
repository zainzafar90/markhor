import type { GitStatusReply } from "../../contract/git/git-status-contract.ts";
import type { ShipRequest } from "../ship-request.ts";

export type SyncActionId = "fetch" | "pull";

export type SyncAction = { id: SyncActionId; label: string; reason: string | null };

const DETACHED = "HEAD is detached; switch to a branch first.";

function fetchReason(status: GitStatusReply): string | null {
  return status.detached ? DETACHED : null;
}

/* pull fetches first, so behind is not required */
function pullReason(status: GitStatusReply): string | null {
  if (status.detached) {
    return DETACHED;
  }

  if (status.upstream === null) {
    return "This branch has no upstream yet. Push it first.";
  }

  if ((status.ahead ?? 0) > 0 && (status.behind ?? 0) > 0) {
    return "Both sides have new commits; pull only fast-forwards.";
  }

  return null;
}

/* shown only when a remote exists */
export function syncActions(status: GitStatusReply): SyncAction[] {
  if (status.remote === null) {
    return [];
  }

  return [
    { id: "fetch", label: "Fetch", reason: fetchReason(status) },
    { id: "pull", label: "Pull", reason: pullReason(status) },
  ];
}

export function isSyncAction(id: string): id is SyncActionId {
  return id === "fetch" || id === "pull";
}

export function syncRequest(id: SyncActionId): ShipRequest {
  return { action: id, body: {} };
}
