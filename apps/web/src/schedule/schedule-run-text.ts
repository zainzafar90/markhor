import type { ScheduleTarget } from "../contract/schedule/schedule-plan-contract.ts";
import type {
  ScheduleRunState,
  ScheduleRunView,
} from "../contract/schedule/schedule-run-contract.ts";

export type ChipTone = "active" | "good" | "warn" | "bad";

export type RunChip = { label: string; reason: string | null; tone: ChipTone };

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
