import { CAPPED, NO_SPEECH, type Notice } from "./dictation-notice.ts";
import type { RecognizerEvent, RecognizerKind, TakeHandle } from "./dictation-recognizer.ts";
import {
  clockVerdict,
  releaseOutcome,
  sameSnapshot,
  secondsLeft,
  snapshotOf,
  type ClockVerdict,
  type PressSource,
  type ReleaseOutcome,
} from "./dictation-take.ts";
import type { Mode, TakeView } from "./dictation-take-types.ts";

/* one take, from press to words in the draft */
export type Run<C> = {
  context: C;
  kind: RecognizerKind;
  handle: TakeHandle | null;
  mode: Mode;
  holding: PressSource | null;
  pressedAt: number;
  listeningAt: number | null;
  partial: string;
  level: number;
  lastTextAt: number | null;
  stopping: boolean;
  capped: boolean;
  stopTick: (() => void) | null;
  stopGrace: (() => void) | null;
};

export function newRun<C>(start: {
  context: C;
  kind: RecognizerKind;
  mode: Mode;
  holding: PressSource | null;
  now: number;
}): Run<C> {
  return {
    ...start,
    pressedAt: start.now,
    handle: null,
    listeningAt: null,
    partial: "",
    level: 0,
    lastTextAt: null,
    stopping: false,
    capped: false,
    stopTick: null,
    stopGrace: null,
  };
}

/* levels and partials only update the run; the tick draws them */
export function hear(
  run: Run<unknown>,
  event: Extract<RecognizerEvent, { kind: "level" | "partial" }>,
  now: number,
): void {
  if (event.kind === "level") {
    run.level = event.level;
    return;
  }

  run.partial = event.text;
  run.lastTextAt = event.text.trim() === "" ? run.lastTextAt : now;
}

/* null when nothing visible changed */
export function nextListeningView(
  current: TakeView,
  run: Run<unknown>,
  now: number,
): TakeView | null {
  if (run.stopping || run.listeningAt === null) {
    return null;
  }

  const elapsedMs = now - run.listeningAt;
  const shown = snapshotOf({ elapsedMs, level: run.level, partial: run.partial });
  const left = secondsLeft(elapsedMs);

  if (
    current.phase === "listening" &&
    current.mode === run.mode &&
    current.left === left &&
    sameSnapshot(current.shown, shown)
  ) {
    return null;
  }

  return { phase: "listening", mode: run.mode, shown, left };
}

export function outcomeAt(run: Run<unknown>, source: PressSource, now: number): ReleaseOutcome {
  return releaseOutcome({
    source,
    heldMs: now - run.pressedAt,
    heard: run.partial !== "",
    listening: run.listeningAt !== null,
  });
}

export function verdictAt(run: Run<unknown>, now: number): ClockVerdict {
  const opened = run.listeningAt ?? now;

  return clockVerdict({
    elapsedMs: now - opened,
    quietMs: now - (run.lastTextAt ?? opened),
    heard: run.partial !== "",
  });
}

/* the note after words were put in the draft, or none were */
export function settledNote(
  run: Run<unknown>,
  final: string,
  delivered: Notice | null,
): Notice | null {
  if (delivered !== null) {
    return delivered;
  }

  if (final.trim() === "" && run.partial.trim() === "") {
    return NO_SPEECH;
  }

  return run.capped ? CAPPED : null;
}
