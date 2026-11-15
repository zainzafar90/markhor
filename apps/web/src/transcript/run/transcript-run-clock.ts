import type { ActiveRun } from "../../contract/conversation/active-run-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { compactingSignal, nextCompacting, type Compacting } from "../waiting/compacting-state.ts";

export type RunTiming = { startedAt: number; endedAt: number | null };

/* only live and active-snapshot runs have times */
export type RunClock = {
  timing(runId: string): RunTiming | null;
  model(): string | null;
  compacting(): Compacting;
  track(event: MarkhorEvent): void;
  seed(run: ActiveRun): void;
  reaction(runId: string): RunReaction | null;
  reacted(runId: string): void;
};

/* live run ends only, not replay */
export type RunReaction = "done" | "failed";

export function createRunClock(): RunClock {
  const timings = new Map<string, RunTiming>();
  const reactions = new Map<string, RunReaction>();
  let model: string | null = null;
  let compacting: Compacting = null;

  return {
    timing: (runId) => timings.get(runId) ?? null,
    model: () => model,
    compacting: () => compacting,
    reaction: (runId) => reactions.get(runId) ?? null,
    reacted: (runId) => void reactions.delete(runId),
    seed(run) {
      const at = Date.parse(run.started_at);

      if (!Number.isNaN(at) && !timings.has(run.run_id)) {
        timings.set(run.run_id, { startedAt: at, endedAt: null });
      }
    },
    track(event) {
      compacting = nextCompacting(compacting, compactingSignal(event), Date.now());

      const at = Date.parse(event.at);

      if (event.run_id === null || Number.isNaN(at)) {
        return;
      }

      if (event.type === "run.started") {
        timings.set(event.run_id, { startedAt: at, endedAt: null });
        model = event.data.model;
        return;
      }

      if (event.type === "run.ended" && event.data.status !== "interrupted") {
        reactions.set(event.run_id, event.data.status === "completed" ? "done" : "failed");
      }

      const started = timings.get(event.run_id);

      if (event.type === "run.ended" && started) {
        timings.set(event.run_id, { ...started, endedAt: at });
      }
    },
  };
}

type StoredTimes = { started_at?: string | undefined; ended_at?: string | undefined };

/* live clock first; reloads have stored times */
export function runTiming(
  clock: RunClock,
  runId: string,
  stored: StoredTimes | undefined,
): RunTiming | null {
  const live = clock.timing(runId);

  if (live !== null || stored?.started_at === undefined || stored.ended_at === undefined) {
    return live;
  }

  const startedAt = Date.parse(stored.started_at);
  const endedAt = Date.parse(stored.ended_at);

  return Number.isNaN(startedAt) || Number.isNaN(endedAt) ? null : { startedAt, endedAt };
}

export function formatElapsed(ms: number): string {
  const total = Number.isFinite(ms) && ms > 0 ? Math.floor(ms / 1_000) : 0;
  const hours = Math.floor(total / 3_600);
  const minutes = Math.floor((total % 3_600) / 60);
  const seconds = total % 60;

  if (hours > 0) {
    return `${hours}h ${minutes}m`;
  }

  if (minutes > 0) {
    return `${minutes}m ${seconds}s`;
  }

  return `${seconds}s`;
}
