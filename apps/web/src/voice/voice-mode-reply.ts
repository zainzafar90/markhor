import { listen } from "./voice-mode-hear.ts";
import { NOT_READ, NOTHING_TO_READ, problem } from "./voice-mode-notices.ts";
import { stepWatch } from "./voice-mode-run-watch.ts";
import { halt, keepPending, needsYou, type Ctx, type Session } from "./voice-mode-session.ts";
import { SPEAK_CAP_SECONDS } from "./voice-mode-rules.ts";
import { REST_ON_SCREEN, type Segment } from "./voice-speakable.ts";

function speak(ctx: Ctx, s: Session, segments: readonly Segment[]): void {
  if (segments.length === 0) {
    listen(ctx, s, NOTHING_TO_READ);
    return;
  }

  ctx.set({ phase: "speaking" });
  s.stopWindow = ctx.deps.later(() => {
    s.stopSay?.();
    s.stopSay = ctx.deps.say([{ blockId: "", blockIndex: -1, text: REST_ON_SCREEN }], () =>
      listen(ctx, s),
    );
  }, SPEAK_CAP_SECONDS * 1_000);
  s.stopSay = ctx.deps.say(segments, (outcome) => {
    s.stopSay = null;
    listen(ctx, s, outcome.kind === "failed" ? problem(outcome.message) : null);
  });
}

function read(ctx: Ctx, s: Session, runId: string): void {
  halt(ctx, s);

  const mine = s.epoch;

  ctx.set({ phase: "preparing" });
  ctx.deps.tone("reply");
  ctx.deps.reply(runId).then(
    (segments) => (s.epoch === mine ? speak(ctx, s, segments) : undefined),
    (error: unknown) => {
      console.warn("markhor: voice mode could not prepare the reply", error);

      if (s.epoch === mine) {
        listen(ctx, s, NOT_READ);
      }
    },
  );
}

export function onRuns(ctx: Ctx, s: Session): void {
  const { phase } = ctx.state().view;

  if (phase === "off" || (phase === "paused" && !s.approvalPaused)) {
    return;
  }

  const active = ctx.deps.runs.activeRunId();
  const step = stepWatch(s.watch ?? { before: null, tracked: null }, active);

  s.watch = step.watch;

  if (ctx.deps.runs.awaiting()) {
    if (s.approvalPaused) {
      return;
    }

    needsYou(ctx, s);
    return;
  }

  s.approvalPaused = false;

  if (step.finished !== null) {
    s.watch = { before: null, tracked: active };
    read(ctx, s, step.finished);
    return;
  }

  if (active !== null && !["waiting", "speaking", "preparing"].includes(phase)) {
    const text = s.take?.text() ?? "";

    if (text.trim() !== "") {
      ctx.deps.keep(text);
    }

    halt(ctx, s);
    keepPending(ctx, s);
    ctx.set({ phase: "waiting", queued: false });
  }
}
