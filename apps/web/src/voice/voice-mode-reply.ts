import { listen } from "./voice-mode-hear.ts";
import { NOT_READ, NOTHING_TO_READ, problem } from "./voice-mode-notices.ts";
import { stepWatch } from "./voice-mode-run-watch.ts";
import { halt, needsYou, type Ctx, type Session } from "./voice-mode-session.ts";
import type { Segment } from "./voice-speakable.ts";

function speak(ctx: Ctx, s: Session, segments: readonly Segment[]): void {
  if (segments.length === 0) {
    listen(ctx, s, NOTHING_TO_READ);
    return;
  }

  ctx.set({ phase: "speaking" });
  s.stopSay = ctx.deps.say(segments, (outcome) => {
    s.stopSay = null;
    listen(ctx, s, outcome.kind === "failed" ? problem(outcome.message) : null);
  });
}

function read(ctx: Ctx, s: Session, runId: string): void {
  halt(s);

  const mine = s.epoch;

  ctx.set({ phase: "preparing" });
  ctx.deps.tone("reply");
  ctx.deps.reply(runId).then(
    (segments) => (s.epoch === mine ? speak(ctx, s, segments) : undefined),
    (error: unknown) => {
      console.warn("zenro: voice mode could not prepare the reply", error);

      if (s.epoch === mine) {
        listen(ctx, s, NOT_READ);
      }
    },
  );
}

/* the chat's runs changed: warn on an approval, read a finished reply */
export function onRuns(ctx: Ctx, s: Session): void {
  const { phase } = ctx.state().view;

  if (phase === "off" || phase === "paused") {
    return;
  }

  if (ctx.deps.runs.awaiting()) {
    needsYou(ctx, s);
    return;
  }

  if (phase !== "waiting" || s.watch === null) {
    return;
  }

  const step = stepWatch(s.watch, ctx.deps.runs.activeRunId());

  s.watch = step.watch;

  if (step.finished !== null) {
    read(ctx, s, step.finished);
  }
}
