import type { SetupStage, SetupStep, StageStatus } from "../../contract/worktree-edit-contract.ts";
import type { ChatStatus } from "../../status/chat-status.ts";

export const STAGE_LABEL: Record<SetupStage, string> = {
  copy_files: "Copy env files",
  script: "Setup script",
};

const RING: Record<StageStatus, ChatStatus> = {
  pending: "queued",
  running: "working",
  succeeded: "done",
  failed: "failed",
  skipped: "stopped",
  cancelled: "stopped",
};

export function stageRing(status: StageStatus): ChatStatus {
  return RING[status];
}

export function setupRunning(steps: readonly SetupStep[]): boolean {
  return steps.some((step) => step.status === "running" || step.status === "pending");
}

export function setupFailed(steps: readonly SetupStep[]): boolean {
  return steps.some((step) => step.status === "failed");
}

/* all good: a single quiet line is enough */
export function setupSettled(steps: readonly SetupStep[]): boolean {
  return steps.every((step) => step.status === "succeeded" || step.status === "skipped");
}

/* one line for a setup that is not done yet */
export function setupLine(steps: readonly SetupStep[]): string {
  if (setupFailed(steps)) {
    const failed = steps.find((step) => step.status === "failed");

    return failed?.detail ? `Setup failed · ${failed.detail}` : "Setup failed";
  }

  return setupRunning(steps) ? "Setting up worktree" : "Setup stopped";
}

/* the file-copy failure alone; a script's own output shows apart */
export function copyFailureLine(steps: readonly SetupStep[]): string | null {
  const copy = steps.filter((step) => step.stage === "copy_files");

  return setupFailed(copy) ? setupLine(copy) : null;
}

/* a worktree whose setup succeeded needs no strip */
export function setupNeedsStrip(steps: readonly SetupStep[]): boolean {
  return steps.length > 0 && !(setupSettled(steps) && !setupFailed(steps));
}
