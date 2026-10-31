import type { TodoStatus } from "../contract/run/todo-contract.ts";
import type { ChatStatus } from "../status/chat-status.ts";
import type { RingProgress } from "../status/status-ring.tsx";
import { formatRunClock } from "../deck/state/deck-run-clock.ts";
import type { TodoSummary } from "./todo-model.ts";

export type StepRing = { status: ChatStatus; progress: RingProgress };

/* done, current at half, pending idle */
export function stepRing(status: TodoStatus): StepRing {
  switch (status) {
    case "completed": {
      return { status: "done", progress: null };
    }
    case "in_progress": {
      return { status: "working", progress: 0.5 };
    }
    case "pending": {
      return { status: "idle", progress: null };
    }
  }
}

/* the header ring: done when finished, filling while the agent works */
export function planRing(summary: TodoSummary, live: boolean): StepRing {
  if (summary.finished) {
    return { status: "done", progress: null };
  }

  if (!live) {
    return { status: "idle", progress: null };
  }

  return { status: "working", progress: summary.total === 0 ? null : summary.done / summary.total };
}

export function planElapsed(startedAt: number, now: number): string {
  return formatRunClock(now - startedAt);
}
