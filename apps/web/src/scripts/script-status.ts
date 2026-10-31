import type { ScriptRun, ScriptRunStatus } from "../contract/workspace/project-script-contract.ts";

export type RunTone = "neutral" | "good" | "bad" | "warn";

const TONE: Record<ScriptRunStatus, RunTone> = {
  running: "neutral",
  succeeded: "good",
  failed: "bad",
  timed_out: "bad",
  stopped: "warn",
  unknown: "warn",
};

export function runTone(run: ScriptRun): RunTone {
  return TONE[run.status];
}

export function durationLabel(fromIso: string, toIso: string): string | null {
  const ms = Date.parse(toIso) - Date.parse(fromIso);

  if (!Number.isFinite(ms) || ms < 0) {
    return null;
  }

  if (ms < 60_000) {
    return `${(ms / 1_000).toFixed(1)}s`;
  }

  return `${Math.floor(ms / 60_000)}m ${Math.round((ms % 60_000) / 1_000)}s`;
}

function statusWords(run: ScriptRun): string {
  switch (run.status) {
    case "running": {
      return "running…";
    }
    case "succeeded": {
      return "succeeded";
    }
    case "failed": {
      return run.exit_code === null ? "failed" : `failed, exit ${run.exit_code}`;
    }
    case "timed_out": {
      return "timed out";
    }
    case "stopped": {
      return "stopped";
    }
    case "unknown": {
      return "outcome unknown, the server restarted";
    }
  }
}

/* "setup failed, exit 3 · 4.2s" */
export function runLabel(run: ScriptRun): string {
  const took = run.ended_at === null ? null : durationLabel(run.started_at, run.ended_at);
  const words = `${run.name} ${statusWords(run)}`;

  return took === null ? words : `${words} · ${took}`;
}
