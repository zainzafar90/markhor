import type { Notice } from "../dictation/dictation-notice.ts";
import { NEEDS_YOU, NEEDS_YOU_NOTICE, note } from "./voice-mode-notices.ts";
import type { RunWatch } from "./voice-mode-run-watch.ts";
import type { Take } from "./voice-mode-take.ts";
import type { EndReason, VoiceDeps, VoiceState } from "./voice-mode-types.ts";

/* one voice mode run, start to end */
export type Session = {
  take: Take | null;
  /* the edit window */
  stopWindow: (() => void) | null;
  stopSay: (() => void) | null;
  stopRuns: () => void;
  releaseMic: () => void;
  releaseScreen: () => void;
  watch: RunWatch | null;
  /* words shown but not yet sent */
  pending: string | null;
  /* a stale promise or speech checks this */
  epoch: number;
};

export type Ctx = {
  deps: VoiceDeps;
  set(view: VoiceState["view"], notice?: Notice | null): void;
  state(): VoiceState;
  end(reason: EndReason): void;
};

/* leaves nothing running; every transition starts here */
export function halt(s: Session): void {
  s.epoch += 1;
  s.take?.cancel();
  s.stopWindow?.();
  s.stopSay?.();
  s.take = null;
  s.stopWindow = null;
  s.stopSay = null;
}

export function keepPending(ctx: Ctx, s: Session): void {
  if (s.pending !== null) {
    ctx.deps.keep(s.pending);
    s.pending = null;
  }
}

export function pause(ctx: Ctx, s: Session, notice: Notice | null): void {
  halt(s);
  keepPending(ctx, s);
  ctx.set({ phase: "paused" }, notice);
}

export function sayNote(ctx: Ctx, s: Session, text: string): void {
  s.stopSay?.();
  s.stopSay = ctx.deps.say(note(text), () => void (s.stopSay = null));
}

export function needsYou(ctx: Ctx, s: Session): void {
  pause(ctx, s, NEEDS_YOU_NOTICE);
  sayNote(ctx, s, NEEDS_YOU);
}
