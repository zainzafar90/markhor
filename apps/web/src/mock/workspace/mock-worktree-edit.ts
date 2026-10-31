import type { ApiResult } from "../../api/markhor-api.ts";
import type {
  BranchRenamedReply,
  ForceRemove,
  ForceRemoveReply,
} from "../../contract/git/worktree-edit-contract.ts";
import type {
  CleanupKept,
  CleanupReason,
  CleanupRemoved,
  CleanupReport,
  CleanupRequest,
  CleanupSkipped,
} from "../../contract/git/worktree-cleanup-contract.ts";
import { branchProblem } from "../../worktrees/new-chat/branch-name.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { keepReasons, setWorktreeState } from "./mock-worktrees.ts";
import type { MockWorktree } from "./mock-workspace-state.ts";

const DAY_MS = 86_400_000;

export function renameMockBranch(
  journal: MockJournal,
  worktreeId: string,
  branch: string,
): ApiResult<BranchRenamedReply> {
  const worktree = journal.workspace.worktrees.get(worktreeId);

  if (!worktree || worktree.state === "removed") {
    return rejection(journal, "not_found", "worktree not found");
  }

  if (worktree.pr_number !== null) {
    return rejection(journal, "invalid", "the branch has a pull request, so it can't be renamed");
  }

  const problem = branchProblem(branch);
  const taken = [...journal.workspace.worktrees.values()].some(
    (each) => each !== worktree && each.state !== "removed" && each.branch === branch,
  );

  if (problem !== null || taken) {
    return rejection(journal, "invalid", problem ?? `${branch} already exists`);
  }

  worktree.branch = branch;

  return ok(200, { environment_id: journal.environmentId, worktree_id: worktreeId, branch });
}

export function forceRemoveMock(
  journal: MockJournal,
  worktreeId: string,
  body: ForceRemove,
): ApiResult<ForceRemoveReply> {
  const worktree = journal.workspace.worktrees.get(worktreeId);

  if (!worktree || worktree.state === "removed") {
    return rejection(journal, "not_found", "worktree not found");
  }

  if (
    body.confirmation !== worktree.branch ||
    body.uncommitted !== worktree.uncommitted ||
    body.unpushed !== worktree.unpushed
  ) {
    return rejection(
      journal,
      "confirm_required",
      `type ${worktree.branch} to remove it; ${worktree.uncommitted} uncommitted, ${worktree.unpushed} unpushed`,
    );
  }

  if (journal.conversations.get(worktree.conversation_id)?.activeRun) {
    return rejection(journal, "run_active", "a run is active in this chat");
  }

  setWorktreeState(journal, worktree, "removed");

  return ok(200, {
    environment_id: journal.environmentId,
    worktree_id: worktreeId,
    recovery_ref: `refs/markhor/recovery/${worktreeId}`,
  });
}

function reasonFor(
  journal: MockJournal,
  worktree: MockWorktree,
  now: number,
): CleanupReason | null {
  const { cleanup_after_merge: afterMerge, idle_days: idleDays } =
    journal.workspace.worktreeSettings;

  if (worktree.state === "merged" && afterMerge) {
    return "merged";
  }

  const since = Date.parse(
    journal.conversations.get(worktree.conversation_id)?.lastActivityAt ?? worktree.created_at,
  );

  return idleDays !== null && now - since > idleDays * DAY_MS ? "idle" : null;
}

function removedRow(worktree: MockWorktree, reason: CleanupReason): CleanupRemoved {
  return {
    worktree_id: worktree.worktree_id,
    branch: worktree.branch,
    path: worktree.path,
    reason,
    size_bytes: worktree.sizeBytes ?? null,
  };
}

/* idle worktrees need no merge; every other guard holds */
export function cleanupMock(journal: MockJournal, body: CleanupRequest): ApiResult<CleanupReport> {
  const removed: CleanupRemoved[] = [];
  const kept: CleanupKept[] = [];
  const skipped: CleanupSkipped[] = [];
  const ids = body.ids ?? [...journal.workspace.worktrees.keys()];

  for (const id of new Set(ids)) {
    const worktree = journal.workspace.worktrees.get(id);

    if (worktree === undefined) {
      skipped.push({ worktree_id: id, reason: "Worktree no longer exists" });
      continue;
    }

    const reason = reasonFor(journal, worktree, Date.now());
    const inScope = body.project_id === undefined || worktree.project_id === body.project_id;

    if (worktree.state === "removed" || worktree.kind !== "folder" || !inScope || !reason) {
      if (body.ids !== undefined) {
        skipped.push({ worktree_id: id, reason: "Worktree no longer qualifies for cleanup" });
      }

      continue;
    }

    const blocking = keepReasons(journal, worktree).filter(
      (each) => reason === "merged" || each !== "not_merged",
    );

    if (blocking.length > 0) {
      kept.push({ worktree_id: worktree.worktree_id, branch: worktree.branch, reasons: blocking });
      continue;
    }

    removed.push(removedRow(worktree, reason));

    if (!body.dry_run) {
      setWorktreeState(journal, worktree, "removed");
    }
  }

  return ok(200, {
    environment_id: journal.environmentId,
    dry_run: body.dry_run,
    removed,
    kept,
    ...(skipped.length > 0 && { skipped }),
  });
}
