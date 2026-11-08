import { CAPPED, MIC_MAY_BE_ON, NO_SPEECH, type Notice } from "./dictation-notice.ts";
import type { RecognizerEvent, RecognizerKind, TakeHandle } from "./dictation-recognizer.ts";
import {
  clockVerdict,
  releaseOutcome,
  sameSnapshot,
  secondsLeft,
  snapshotOf,
  AWAY_GRACE_MS,
  type ClockVerdict,
  type PressSource,
  type ReleaseOutcome,
} from "./dictation-take.ts";
import type { Mode, TakeDeps, TakeView } from "./dictation-take-types.ts";

/* one take, press to inserted words */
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
  inserted: string | null;
  /* window blurred before the microphone opened */
  away: boolean;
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
    inserted: null,
    away: false,
    stopTick: null,
    stopGrace: null,
  };
}

/* falls back to last partial */
export function deliverText<C>(
  deps: Pick<TakeDeps<C>, "finish">,
  run: Run<C>,
  text: string,
): Notice | null {
  const spoken = text.trim() === "" ? run.partial : text;

  if (spoken.trim() === "") {
    return null;
  }

  run.inserted = spoken.trim();

  return deps.finish({ text: spoken, context: run.context });
}

export function retainHandle(run: Run<unknown>, handle: TakeHandle, active: boolean): void {
  run.handle = handle;

  if (!active) {
    handle.cancel();
  }
}

/* tick draws levels and partials */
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

/* checked once, after the grace */
export function strandedAt(run: Run<unknown>, now: number, foreground: () => boolean): boolean {
  if (!run.away || run.listeningAt === null || now - run.listeningAt < AWAY_GRACE_MS) {
    return false;
  }

  run.away = false;
  return !foreground();
}

/* note to show once a take settles */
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

type Shown = { get(): { notice: Notice | null }; show(notice: Notice | null): void };

/* an unconfirmed close shows until real end */
export function cancelHandle(handle: TakeHandle | null, shown: Shown): void {
  handle?.cancel().then(
    (closed) => {
      if (closed) {
        return;
      }

      shown.show(MIC_MAY_BE_ON);
      handle.closed?.then(() => {
        if (shown.get().notice === MIC_MAY_BE_ON) {
          shown.show(null);
        }
      });
    },
    (error: unknown) => {
      console.error("markhor: dictation cancel failed", error);
      shown.show(MIC_MAY_BE_ON);
    },
  );
}
