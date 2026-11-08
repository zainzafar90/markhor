import { HINT, NO_SPEECH, noticeForFailure, type Notice } from "./dictation-notice.ts";
import type { Failure, RecognizerEvent } from "./dictation-recognizer.ts";
import {
  hear,
  newRun,
  nextListeningView,
  outcomeAt,
  retainHandle,
  settledNote,
  strandedAt,
  verdictAt,
  type Run,
} from "./dictation-take-run.ts";
import type { Mode, TakeController, TakeDeps, TakeState } from "./dictation-take-types.ts";
import { STOP_GRACE_MS, TICK_MS, type PressSource } from "./dictation-take.ts";

const IDLE: TakeState = { view: { phase: "idle" }, notice: null, inserted: null };

export function createTakeController<C>(deps: TakeDeps<C>): TakeController {
  let state = IDLE;
  let run: Run<C> | null = null;
  const listeners = new Set<() => void>();

  function set(next: Partial<TakeState>): void {
    state = { ...state, ...next };
    listeners.forEach((listener) => listener());
  }

  function end(r: Run<C>, notice: Notice | null): void {
    r.stopTick?.();
    r.stopGrace?.();

    run = run === r ? null : run;
    set({ view: IDLE.view, notice, inserted: r.inserted });
  }

  function publish(r: Run<C>): void {
    const view = run === r ? nextListeningView(state.view, r, deps.now()) : null;

    if (view !== null) {
      set({ view });
    }
  }

  /* falls back to last partial */
  function deliver(r: Run<C>, text: string): Notice | null {
    const spoken = text.trim() === "" ? r.partial : text;

    if (spoken.trim() === "") {
      return null;
    }

    r.inserted = spoken.trim();

    return deps.finish({ text: spoken, context: r.context });
  }

  function abort(r: Run<C>, notice: Notice | null): void {
    r.handle?.cancel();
    end(r, notice);
  }

  function stopRun(r: Run<C>): void {
    if (r.stopping) {
      return;
    }

    if (r.listeningAt === null) {
      abort(r, null);
      return;
    }

    r.stopping = true;
    r.stopTick?.();
    r.stopTick = null;
    set({ view: { phase: "finishing" } });
    r.stopGrace = deps.later(() => {
      r.handle?.cancel();
      end(r, settledNote(r, "", deliver(r, "")));
    }, STOP_GRACE_MS);
    r.handle?.stop();
  }

  function tick(r: Run<C>): void {
    const verdict = run === r ? verdictAt(r, deps.now()) : "continue";

    if (run === r && strandedAt(r, deps.now(), deps.foreground)) {
      abort(r, null);
    } else if (verdict === "silence-cancel") {
      abort(r, NO_SPEECH);
    } else if (verdict === "continue") {
      publish(r);
    } else {
      r.capped = verdict === "cap";
      stopRun(r);
    }
  }

  function fail(r: Run<C>, failure: Failure): void {
    r.handle?.cancel();

    /* a failure never throws away words already heard */
    if (failure.reason !== "denied") {
      deliver(r, "");
    }

    end(r, noticeForFailure(failure, r.kind));
  }

  function onEvent(r: Run<C>, event: RecognizerEvent): void {
    if (run !== r) {
      return;
    }

    switch (event.kind) {
      case "listening": {
        r.listeningAt = deps.now();
        r.stopTick = deps.every(() => tick(r), TICK_MS);
        publish(r);
        return;
      }
      case "level":
      case "partial": {
        hear(r, event, deps.now());
        return;
      }
      case "final": {
        end(r, settledNote(r, event.text, deliver(r, event.text)));
        return;
      }
      case "failed": {
        fail(r, event.failure);
      }
    }
  }

  function begin(source: PressSource | null, mode: Mode): void {
    const recognizer = deps.recognizer();

    if (run !== null || recognizer === null) {
      return;
    }

    const context = deps.begin();
    const r = newRun({ context, kind: recognizer.kind, mode, holding: source, now: deps.now() });

    run = r;
    set({ view: { phase: "starting" }, notice: null, inserted: null });

    try {
      const handle = recognizer.start({ language: deps.language() }, (event) => onEvent(r, event));
      retainHandle(r, handle, run === r);
    } catch (error) {
      console.warn("markhor: dictation did not start", error);
      end(r, { kind: "error", text: "Dictation could not start", action: null });
    }
  }

  function press(source: PressSource): void {
    if (run === null) {
      begin(source, "hold");
    } else if (run.listeningAt === null || run.mode === "toggle") {
      stopRun(run);
    }
  }

  function release(source: PressSource): void {
    const r = run;

    if (r === null || r.holding !== source) {
      return;
    }

    r.holding = null;

    const outcome = outcomeAt(r, source, deps.now());

    if (outcome === "stop") {
      stopRun(r);
    } else if (outcome === "cancel-hint") {
      abort(r, HINT);
    } else {
      r.mode = "toggle";
      publish(r);
    }
  }

  return {
    get: () => state,
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    press,
    release,
    cancelHold: (source) => run && run.holding === source && stopRun(run),
    toggle: () => (run === null ? begin(null, "toggle") : stopRun(run)),
    /* permission prompts may blur the window */
    stop: () => run && (run.listeningAt === null ? void (run.away = true) : stopRun(run)),
    hide: () => run && stopRun(run),
    cancel: () => run && abort(run, null),
    dismiss: () => set({ notice: null }),
    dispose: () => run && stopRun(run),
  };
}
