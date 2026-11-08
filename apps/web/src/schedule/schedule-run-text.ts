import type { ScheduleTarget } from "../contract/schedule/schedule-plan-contract.ts";
import type {
  ScheduleRunState,
  ScheduleRunView,
} from "../contract/schedule/schedule-run-contract.ts";

type ChipTone = "active" | "good" | "warn" | "bad";

type RunChip = { label: string; reason: string | null; tone: ChipTone };

const LABELS: Record<ScheduleRunState, string> = {
  pending: "Pending",
  queued: "Queued",
  running: "Running",
  done: "Done",
  failed: "Failed",
  skipped: "Skipped",
  missed: "Missed",
};

const TONES: Record<ScheduleRunState, ChipTone> = {
  pending: "active",
  queued: "active",
  running: "active",
  done: "good",
  failed: "bad",
  skipped: "warn",
  missed: "warn",
};

export function runChip(run: ScheduleRunView): RunChip {
  return { label: LABELS[run.state], reason: run.reason, tone: TONES[run.state] };
}

/* must equal the server's Skip::WorktreeCap reason */
const WORKTREE_LIMIT_REASON = "worktree limit";

export function cleanupOffer(
  run: ScheduleRunView,
  target: ScheduleTarget,
): { projectId: string } | null {
  if (run.state !== "skipped" || run.reason !== WORKTREE_LIMIT_REASON) {
    return null;
  }

  return target.kind === "new_chat" ? { projectId: target.project_id } : null;
}

/* what the page knows by id */
export type TargetNames = {
  chatTitle(conversationId: string): string | null;
  projectName(projectId: string): string | null;
};

export function targetText(target: ScheduleTarget, names: TargetNames): string {
  if (target.kind === "chat") {
    return names.chatTitle(target.conversation_id) ?? "A chat that isn't loaded";
  }

  const project = names.projectName(target.project_id);
  const where = project === null ? "a project that isn't loaded" : project;
  const suffix = target.mode === "worktree" && project !== null ? " (worktree)" : "";

  return `New chat in ${where}${suffix}`;
}
