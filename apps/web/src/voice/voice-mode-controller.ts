import { listen } from "./voice-mode-hear.ts";
import { DICTATION_BUSY, IN_COMPOSER, endNotice, problem } from "./voice-mode-notices.ts";
import { watchPlayback } from "./voice-mode-playback.ts";
import { onRuns } from "./voice-mode-reply.ts";
import { halt, keepPending, pause, type Ctx, type Session } from "./voice-mode-session.ts";
import type { EndReason, VoiceController, VoiceDeps, VoiceState } from "./voice-mode-types.ts";

const OFF: VoiceState = { view: { phase: "off" }, notice: null };

function newSession(deps: VoiceDeps, releaseMic: () => void): Session {
  return {
    take: null,
    stopWindow: null,
    stopSay: null,
    stopRuns: () => {},
    stopReading: () => {},
    waitingForReader: false,
    closingMic: null,
    releaseMic,
    releaseScreen: deps.hold(),
    watch: { before: null, tracked: deps.runs.activeRunId() },
    approvalPaused: false,
    idleSince: deps.now(),
    pending: null,
    epoch: 0,
  };
}

export function createVoiceMode(deps: VoiceDeps): VoiceController {
  let state = OFF;
  let session: Session | null = null;
  const listeners = new Set<() => void>();
  const ctx: Ctx = {
    deps,
    state: () => state,
    set(view, notice = null) {
      state = { view, notice };
      listeners.forEach((listener) => listener());
    },
    end,
  };

  function end(reason: EndReason): void {
    const s = session;

    if (s === null) {
      return;
    }

    session = null;
    s.stopReading();
    keepPending(ctx, s);
    halt(ctx, s);
    s.stopRuns();
    s.releaseScreen();
    s.releaseMic();
    ctx.set(OFF.view, endNotice(reason));
  }

  function start(): void {
    if (session !== null) {
      return;
    }

    const why = deps.block();

    if (why !== null) {
      ctx.set(OFF.view, problem(why));
      return;
    }

    const releaseMic = deps.claim();

    if (releaseMic === null) {
      ctx.set(OFF.view, DICTATION_BUSY);
      return;
    }

    const s = newSession(deps, releaseMic);

    session = s;
    s.stopRuns = deps.runs.subscribe(() => onRuns(ctx, s));
    s.stopReading = watchPlayback(ctx, s);
    listen(ctx, s);
  }

  function when(phases: readonly string[], act: (s: Session) => void): void {
    if (session !== null && phases.includes(state.view.phase)) {
      act(session);
    }
  }

  const finishSpeaking = (): void => when(["listening"], (s) => s.take?.finish());
  const interrupt = (): void =>
    when(["speaking", "preparing"], (s) => {
      s.waitingForReader = false;
      halt(ctx, s);
      deps.reading.stop();
      listen(ctx, s);
    });
  const listenAgain = (): void => when(["paused"], (s) => listen(ctx, s));
  const edit = (): void =>
    when(["confirming"], (s) => {
      keepPending(ctx, s);
      pause(ctx, s, IN_COMPOSER);
    });

  function recheck(): void {
    if (session !== null && deps.recognizer() === null) {
      end("consent");
    }
  }

  function press(): void {
    switch (state.view.phase) {
      case "off": {
        start();
        return;
      }
      case "listening": {
        finishSpeaking();
        return;
      }
      case "speaking":
      case "preparing": {
        interrupt();
        return;
      }
      case "confirming": {
        edit();
        return;
      }
      case "paused": {
        listenAgain();
        return;
      }
      default: {
        end("user");
      }
    }
  }

  return {
    get: () => state,
    subscribe(listener) {
      listeners.add(listener);

      return () => void listeners.delete(listener);
    },
    start,
    press,
    finishSpeaking,
    interrupt,
    listenAgain,
    edit,
    recheck,
    end,
    dismiss: () => ctx.set(state.view),
  };
}
