import { noticeForFailure, type Notice } from "../dictation/dictation-notice.ts";
import type { Failure } from "../dictation/dictation-recognizer.ts";
import {
  CAPPED,
  NO_SPEECH,
  OFFLINE_SEND,
  QUEUED,
  STOPPED_EARLY,
  STOPPED_QUIET,
  problem,
} from "./voice-mode-notices.ts";
import { CONFIRM_MS } from "./voice-mode-rules.ts";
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

/* the words are final; an approval waiting means nothing is sent */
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

  halt(s);
  s.pending = words;
  ctx.set({ phase: "confirming", text: words });
  s.stopWindow = ctx.deps.later(() => send(ctx, s, words), CONFIRM_MS);
}

/* opens the mic for one utterance */
export function listen(ctx: Ctx, s: Session, notice: Notice | null = null): void {
  const { deps } = ctx;

  halt(s);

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
  s.take = openTake(
    {
      ...deps,
      recognizer: reopening(recognizer, deps.now),
      language: deps.language(),
      silenceMs: deps.silenceMs(),
    },
    {
      listening: () => deps.tone("listening"),
      frame: (shown) => ctx.set({ phase: "listening", shown }, ctx.state().notice),
      finishing: () => ctx.set({ phase: "finishing" }, ctx.state().notice),
      settled: (text) => confirm(ctx, s, text),
      early: (text) => stoppedEarly(ctx, s, text),
      timeout: (kind, text) => (kind === "idle" ? ctx.end("idle") : capped(ctx, s, text)),
      failed: (failure, text) => failedTake(ctx, s, failure, text),
    },
  );
}
