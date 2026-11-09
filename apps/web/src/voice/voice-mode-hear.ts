import { noticeForFailure, type Notice } from "../dictation/dictation-notice.ts";
import type { Failure, Recognizer } from "../dictation/dictation-recognizer.ts";
import {
  CAPPED,
  NO_SPEECH,
  OFFLINE_SEND,
  QUEUED,
  STOPPED_EARLY,
  STOPPED_QUIET,
  problem,
} from "./voice-mode-notices.ts";
import { CONFIRM_MS, IDLE_MS } from "./voice-mode-rules.ts";
import { reopening } from "./voice-mode-reopen.ts";
import { startWatch } from "./voice-mode-run-watch.ts";
import { halt, needsYou, pause, sayNote, type Ctx, type Session } from "./voice-mode-session.ts";
import { openTake } from "./voice-mode-take.ts";

function stoppedEarly(ctx: Ctx, s: Session, text: string): void {
  if (text.trim() === "") {
    pause(ctx, s, STOPPED_QUIET);
    return;
  }

  ctx.deps.keep(text);
  pause(ctx, s, STOPPED_EARLY);
}

function failedTake(ctx: Ctx, s: Session, failure: Failure, text: string): void {
  if (text.trim() !== "") {
    ctx.deps.keep(text);
  }

  pause(ctx, s, noticeForFailure(failure, ctx.deps.recognizer()?.kind ?? "mock"));
}

function capped(ctx: Ctx, s: Session, text: string): void {
  ctx.deps.keep(text);
  pause(ctx, s, CAPPED);
}

/* never send while an approval waits */
function send(ctx: Ctx, s: Session, words: string): void {
  const { deps } = ctx;

  if (deps.runs.awaiting()) {
    needsYou(ctx, s);
    return;
  }

  const before = deps.runs.activeRunId();
  const outcome = deps.send(words);

  s.pending = null;

  if (outcome.kind === "failed") {
    deps.keep(words);
    pause(ctx, s, problem(outcome.message));
    return;
  }

  deps.tone("sent");
  s.watch = startWatch(before);
  ctx.set({ phase: "waiting", queued: before !== null });

  if (!deps.online()) {
    sayNote(ctx, s, OFFLINE_SEND);
  } else if (before !== null) {
    sayNote(ctx, s, QUEUED);
  }
}

function confirm(ctx: Ctx, s: Session, text: string): void {
  const words = text.trim();

  if (words === "") {
    listen(ctx, s, NO_SPEECH);
    return;
  }

  halt(ctx, s);
  s.pending = words;
  s.idleSince = ctx.deps.now();
  ctx.set({ phase: "confirming", text: words });
  s.stopWindow = ctx.deps.later(() => send(ctx, s, words), CONFIRM_MS);
}

function openMic(ctx: Ctx, s: Session, recognizer: Recognizer): void {
  const { deps } = ctx;

  s.take = openTake(
    {
      ...deps,
      recognizer: reopening(recognizer, deps.now),
      language: deps.language(),
      silenceMs: deps.silenceMs(),
    },
    {
      listening: () => {
        s.stopWindow = deps.later(() => ctx.end("idle"), IDLE_MS - (deps.now() - s.idleSince));
      },
      frame: (shown) => {
        if (shown.partial.trim() !== "") {
          s.stopWindow?.();
          s.stopWindow = null;
        }

        ctx.set({ phase: "listening", shown }, ctx.state().notice);
      },
      finishing: () => ctx.set({ phase: "finishing" }, ctx.state().notice),
      settled: (text) => confirm(ctx, s, text),
      early: (text) => stoppedEarly(ctx, s, text),
      timeout: (kind, text) => (kind === "idle" ? ctx.end("idle") : capped(ctx, s, text)),
      failed: (failure, text) => failedTake(ctx, s, failure, text),
    },
  );
}

export function listen(ctx: Ctx, s: Session, notice: Notice | null = null): void {
  const { deps } = ctx;

  halt(ctx, s);

  if (deps.reading.state().kind === "reading") {
    s.waitingForReader = true;
    ctx.set({ phase: "speaking" }, notice);
    return;
  }

  s.waitingForReader = false;

  if (notice !== NO_SPEECH) {
    s.idleSince = deps.now();
  }

  if (s.closingMic !== null) {
    const closing = s.closingMic;
    const mine = s.epoch;

    ctx.set({ phase: "starting" }, notice);
    closing.then(
      (closed) => {
        if (s.epoch === mine) {
          s.closingMic = null;

          if (closed) {
            listen(ctx, s, notice);
          } else {
            pause(ctx, s, problem("Microphone could not close"));
          }
        }
      },
      (error: unknown) => {
        console.warn("markhor: microphone could not close", error);

        if (s.epoch === mine) {
          s.closingMic = null;
          pause(ctx, s, problem("Microphone could not close"));
        }
      },
    );
    return;
  }

  const recognizer = deps.recognizer();

  if (recognizer === null) {
    pause(ctx, s, problem("Voice mode has no microphone here"));
    return;
  }

  if (deps.runs.awaiting()) {
    needsYou(ctx, s);
    return;
  }

  ctx.set({ phase: "starting" }, notice);
  /* mic opens only after the tone ends */
  const toneMs = deps.tone("listening");

  if (toneMs <= 0) {
    openMic(ctx, s, recognizer);
    return;
  }

  s.stopWindow = deps.later(() => {
    s.stopWindow = null;
    openMic(ctx, s, recognizer);
  }, toneMs);
}
