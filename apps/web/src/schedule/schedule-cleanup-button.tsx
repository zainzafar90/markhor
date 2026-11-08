import type { ReactElement } from "react";

import type { ScheduleRunView } from "../contract/schedule/schedule-run-contract.ts";
import type { ScheduleTarget } from "../contract/schedule/schedule-plan-contract.ts";
import { cleanupOffer } from "./schedule-run-text.ts";

/* a worktree-limit skip offers the way out */
export function ScheduleCleanupButton(props: {
  run: ScheduleRunView;
  target: ScheduleTarget;
  onOpenWorktrees(projectId: string): void;
}): ReactElement | null {
  const offer = cleanupOffer(props.run, props.target);

  if (offer === null) {
    return null;
  }

  return (
    <button
      type="button"
      className="button small quiet"
      onClick={() => props.onOpenWorktrees(offer.projectId)}
    >
      Clean up worktrees
    </button>
  );
}
