import type { SetupStep } from "../../contract/worktree-edit-contract.ts";

export function setupVisible(
  steps: readonly SetupStep[],
  notice: string | null,
  error: Error | null,
): boolean {
  return steps.length > 0 || notice !== null || error !== null;
}
