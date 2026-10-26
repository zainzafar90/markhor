import { listen } from "./voice-mode-hear.ts";
import { halt, keepPending, type Ctx, type Session } from "./voice-mode-session.ts";

export function watchPlayback(ctx: Ctx, s: Session): () => void {
  return ctx.deps.reading.subscribe(() => {
    const reading = ctx.deps.reading.state().kind === "reading";

    if (!reading && s.waitingForReader && ctx.state().view.phase === "speaking") {
      s.waitingForReader = false;
      listen(ctx, s);
      return;
    }

    if (!reading || !["starting", "listening", "finishing"].includes(ctx.state().view.phase)) {
      return;
    }

    const text = s.take?.text() ?? "";
    if (s.pending === null && text.trim() !== "") {
      ctx.deps.keep(text);
    }

    halt(ctx, s);
    keepPending(ctx, s);
    s.waitingForReader = true;
    ctx.set({ phase: "speaking" });
  });
}
