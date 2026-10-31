import { readExact, readNullableUuid, readUuid, readUuidItem } from "../contract-reader.ts";
import { readKeepReason, type KeepReason } from "./worktree-contract.ts";

export const CLEANUP_REASONS = ["merged", "idle"] as const;

export type CleanupReason = (typeof CLEANUP_REASONS)[number];

export type CleanupRequest = { dry_run: boolean; project_id?: string; ids?: string[] };

export type CleanupRemoved = {
  worktree_id: string;
  branch: string;
  path: string;
  reason: CleanupReason;
  size_bytes: number | null;
};

export type CleanupKept = { worktree_id: string; branch: string; reasons: KeepReason[] };

export type CleanupSkipped = { worktree_id: string; reason: string };

/* dry run: removed lists what would go */
export type CleanupReport = {
  environment_id: string;
  dry_run: boolean;
  removed: CleanupRemoved[];
  kept: CleanupKept[];
  skipped?: CleanupSkipped[];
};

export function readCleanupRequest(value: unknown): CleanupRequest {
  const request = readExact(value, "cleanup_request", ["dry_run"], ["project_id", "ids"]);
  const project =
    request.raw("project_id") === undefined ? null : readNullableUuid(request, "project_id");

  return {
    dry_run: request.bool("dry_run"),
    ...(project !== null && { project_id: project }),
    ...(request.raw("ids") !== undefined && {
      ids: request.list("ids").map((id, index) => readUuidItem(id, `ids[${index}]`)),
    }),
  };
}

export function readCleanupReport(value: unknown): CleanupReport {
  const report = readExact(
    value,
    "cleanup_report",
    ["environment_id", "dry_run", "removed", "kept"],
    ["skipped"],
  );

  return {
    environment_id: readUuid(report, "environment_id"),
    dry_run: report.bool("dry_run"),
    removed: report.list("removed").map((item, index) => {
      const row = readExact(item, `removed[${index}]`, [
        "worktree_id",
        "branch",
        "path",
        "reason",
        "size_bytes",
      ]);

      return {
        worktree_id: readUuid(row, "worktree_id"),
        branch: row.str("branch"),
        path: row.str("path"),
        reason: row.oneOf("reason", CLEANUP_REASONS),
        size_bytes: row.nullableUint("size_bytes"),
      };
    }),
    ...(report.raw("skipped") !== undefined && {
      skipped: report.list("skipped").map((item, index) => {
        const row = readExact(item, `skipped[${index}]`, ["worktree_id", "reason"]);

        return { worktree_id: readUuid(row, "worktree_id"), reason: row.str("reason") };
      }),
    }),
    kept: report.list("kept").map((item, index) => {
      const row = readExact(item, `kept[${index}]`, ["worktree_id", "branch", "reasons"]);

      return {
        worktree_id: readUuid(row, "worktree_id"),
        branch: row.str("branch"),
        reasons: row
          .list("reasons")
          .map((reason, at) => readKeepReason(reason, `kept[${index}].reasons[${at}]`)),
      };
    }),
  };
}
