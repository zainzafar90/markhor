import type { Harness } from "../contract/harness-contract.ts";
import type { AgentLimits, LimitWindow } from "../contract/usage-limits-contract.ts";

export type LimitLevel = "ok" | "warning" | "critical";

export type ResetState =
  | { kind: "ahead"; iso: string; text: string }
  | { kind: "passed"; iso: string }
  | { kind: "unknown" };

export type WindowView = {
  id: string;
  label: string;
  percent: number | null;
  level: LimitLevel;
  reset: ResetState;
};

export type AgentLimitsView =
  | {
      kind: "observed";
      harness: Harness;
      plan: string | null;
      observedAt: string;
      windows: WindowView[];
    }
  | { kind: "unknown" | "unsupported"; harness: Harness; reason: string };

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/* only Claude and Codex have a limits source */
const NO_READING: Record<Harness, { kind: "unknown" | "unsupported"; reason: string }> = {
  claude: {
    kind: "unknown",
    reason: "Claude Code reports limits only during a turn. None seen yet.",
  },
  codex: { kind: "unknown", reason: "Codex hasn't answered a limits check yet." },
  opencode: { kind: "unsupported", reason: "OpenCode doesn't report subscription limits." },
  pi: { kind: "unsupported", reason: "Pi doesn't report subscription limits." },
  fake: { kind: "unknown", reason: "The fake agent hasn't reported limits yet." },
};

export function limitLevel(fraction: number | null): LimitLevel {
  if (fraction === null || fraction < 0.75) {
    return "ok";
  }

  return fraction < 0.9 ? "warning" : "critical";
}

export function durationText(ms: number): string {
  if (ms < MINUTE) {
    return "<1m";
  }

  if (ms < HOUR) {
    return `${Math.floor(ms / MINUTE)}m`;
  }

  if (ms < DAY) {
    return `${Math.floor(ms / HOUR)}h ${Math.floor((ms % HOUR) / MINUTE)}m`;
  }

  return `${Math.floor(ms / DAY)}d ${Math.floor((ms % DAY) / HOUR)}h`;
}

export function resetState(iso: string | null, now: number): ResetState {
  const at = iso === null ? Number.NaN : Date.parse(iso);

  if (iso === null || !Number.isFinite(at)) {
    return { kind: "unknown" };
  }

  if (at <= now) {
    return { kind: "passed", iso };
  }

  return { kind: "ahead", iso, text: durationText(at - now) };
}

function windowView(window: LimitWindow, now: number): WindowView {
  const reset = resetState(window.resets_at, now);
  const percent = window.used_fraction === null ? null : Math.round(window.used_fraction * 100);

  return {
    id: window.id,
    label: window.label,
    percent,
    level: reset.kind === "passed" ? "ok" : limitLevel(window.used_fraction),
    reset,
  };
}

export function agentLimitsView(agent: AgentLimits, now: number): AgentLimitsView {
  if (agent.latest === null) {
    return { ...NO_READING[agent.harness], harness: agent.harness };
  }

  return {
    kind: "observed",
    harness: agent.harness,
    plan: agent.latest.plan,
    observedAt: agent.latest.observed_at,
    windows: agent.latest.windows.map((window) => windowView(window, now)),
  };
}
