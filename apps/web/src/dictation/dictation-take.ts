export const TAP_MS = 300;
export const MAX_TAKE_MS = 120_000;
export const COUNTDOWN_MS = 15_000;
export const SILENCE_MS = 10_000;
/* no final result: keep last partial */
export const STOP_GRACE_MS = 3_000;
/* permission prompts refocus within this */
export const AWAY_GRACE_MS = 1_000;
/* at most 8 renders a second while listening */
export const TICK_MS = 125;

const LEVEL_STEPS = 8;

export type PressSource = "key" | "pointer";

export type ReleaseOutcome = "stop" | "keep" | "cancel-hint";

/* meaning of releasing the key or button */
export function releaseOutcome(input: {
  source: PressSource;
  heldMs: number;
  heard: boolean;
}): ReleaseOutcome {
  const tapped = input.heldMs < TAP_MS;

  if (input.source === "key" && tapped && !input.heard) {
    return "cancel-hint";
  }

  if (input.source === "pointer" && tapped) {
    return "keep";
  }

  return "stop";
}

export type ClockVerdict = "continue" | "cap" | "silence-cancel" | "silence-stop";

export function clockVerdict(input: {
  elapsedMs: number;
  quietMs: number;
  heard: boolean;
}): ClockVerdict {
  if (input.elapsedMs >= MAX_TAKE_MS) {
    return "cap";
  }

  if (input.quietMs < SILENCE_MS) {
    return "continue";
  }

  return input.heard ? "silence-stop" : "silence-cancel";
}

/* null until the last 15 seconds */
export function secondsLeft(elapsedMs: number): number | null {
  const left = MAX_TAKE_MS - elapsedMs;

  return left > COUNTDOWN_MS ? null : Math.max(1, Math.ceil(left / 1000));
}

/* 0:07 */
export function formatElapsed(seconds: number): string {
  const rest = String(seconds % 60).padStart(2, "0");

  return `${Math.floor(seconds / 60)}:${rest}`;
}

export type Snapshot = { seconds: number; level: number; partial: string };

/* what the strip shows; coarse on purpose */
export function snapshotOf(input: { elapsedMs: number; level: number; partial: string }): Snapshot {
  const level = Math.min(LEVEL_STEPS, Math.max(0, Math.round(input.level * LEVEL_STEPS)));

  return { seconds: Math.floor(input.elapsedMs / 1000), level, partial: input.partial };
}

export function sameSnapshot(a: Snapshot, b: Snapshot): boolean {
  return a.seconds === b.seconds && a.level === b.level && a.partial === b.partial;
}
