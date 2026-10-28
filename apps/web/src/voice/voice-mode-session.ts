import type { Notice } from "../dictation/dictation-notice.ts";
import { NEEDS_YOU, NEEDS_YOU_NOTICE, note } from "./voice-mode-notices.ts";
import type { RunWatch } from "./voice-mode-run-watch.ts";
import type { Take } from "./voice-mode-take.ts";
import type { EndReason, VoiceDeps, VoiceState } from "./voice-mode-types.ts";

export type Session = {
  take: Take | null;
  stopWindow: (() => void) | null;
  stopSay: (() => void) | null;
  stopRuns: () => void;
  stopReading: () => void;
  waitingForReader: boolean;
  closingMic: Promise<boolean> | null;
  releaseMic: () => void;
  releaseScreen: () => void;
  watch: RunWatch | null;
  approvalPaused: boolean;
  idleSince: number;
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
export function halt(ctx: Ctx, s: Session): void {
  s.epoch += 1;
  const closing = s.take?.cancel();

  if (closing) {
    s.closingMic = closing;
    ctx.deps.reading.waitFor(closing);
  }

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
  s.approvalPaused = false;
  s.waitingForReader = false;
  halt(ctx, s);
  keepPending(ctx, s);
  ctx.set({ phase: "paused" }, notice);
}

export function sayNote(ctx: Ctx, s: Session, text: string): void {
  s.stopSay?.();
  s.stopSay = ctx.deps.say(note(text), () => void (s.stopSay = null));
}

export function needsYou(ctx: Ctx, s: Session): void {
  pause(ctx, s, NEEDS_YOU_NOTICE);
  s.approvalPaused = true;
  sayNote(ctx, s, NEEDS_YOU);
}
