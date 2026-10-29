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

export function setupSummary(steps: readonly SetupStep[]): string {
  const details = steps.flatMap((step) => (step.detail === null ? [] : [step.detail]));

  return details.length === 0 ? "Worktree ready" : `Worktree ready · ${details.join(", ")}`;
}
