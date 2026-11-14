import type { OutboxEntry, SendState } from "../send/send-entry.ts";

/* the server answers an interrupt well inside this */
export const STOP_PENDING_MAX_MS = 10_000;

export type StopPhase = "idle" | "pending" | "refused" | "timed_out";

type StopFacts = {
  /* null: this device has not pressed Stop for the run */
  stoppedAt: number | null;
  now: number;
  interrupt: SendState | null;
};

export function stopPhase(facts: StopFacts): StopPhase {
  if (facts.stoppedAt === null) {
    return "idle";
  }

  if (facts.interrupt?.kind === "rejected" || facts.interrupt?.kind === "blocked") {
    return "refused";
  }

  return facts.now - facts.stoppedAt >= STOP_PENDING_MAX_MS ? "timed_out" : "pending";
}

export function interruptStateFor(
  entries: readonly OutboxEntry[],
  runId: string | null,
): SendState | null {
  for (const entry of entries) {
    if (
      entry.kind === "pending" &&
      entry.command.kind === "interrupt" &&
      entry.command.expected_run_id === runId
    ) {
      return entry.state;
    }
  }

  return null;
}

export function stopFailureText(phase: StopPhase): string | null {
  switch (phase) {
    case "refused": {
      return "Stop was refused. Try again.";
    }
    case "timed_out": {
      return "Stop did not take effect. Try again.";
    }
    case "idle":
    case "pending": {
      return null;
    }
  }
}
