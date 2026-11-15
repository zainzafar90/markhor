import type { CompactTrigger } from "../../contract/conversation/context-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";

/* since is client receipt time, not server clock */
export type Compacting = { trigger: CompactTrigger; since: number } | null;

export type CompactingSignal = { kind: "started"; trigger: CompactTrigger } | { kind: "cleared" };

/* a boundary or run end clears it */
export function compactingSignal(event: MarkhorEvent): CompactingSignal | null {
  switch (event.type) {
    case "run.compacting": {
      return { kind: "started", trigger: event.data.trigger };
    }
    case "run.compacted":
    case "run.ended":
    case "run.started": {
      return { kind: "cleared" };
    }
    case "run.notice": {
      return event.data.kind === "compaction_failed" ? { kind: "cleared" } : null;
    }
    default: {
      return null;
    }
  }
}

export function nextCompacting(
  state: Compacting,
  signal: CompactingSignal | null,
  now: number,
): Compacting {
  if (signal === null) {
    return state;
  }

  return signal.kind === "started" ? { trigger: signal.trigger, since: now } : null;
}

/* the phone's compacting_line, muted like thinking */
export function compactingLine(elapsedMs: number): string {
  const seconds = Math.max(0, Math.floor(elapsedMs / 1_000));

  return `${seconds}s · compacting context…`;
}
