import type { ReadOwner, ReadState, Reader, ReaderEnv } from "./voice-reader-types.ts";
import type { Segment } from "./voice-speakable.ts";
import type { SpeakHandle } from "./voice-synth-types.ts";

type Live = {
  owner: ReadOwner;
  segments: readonly Segment[];
  index: number;
  handle: SpeakHandle;
  paused: boolean;
  /* speed changed while paused */
  stale: boolean;
  token: number;
};

export function createReader(env: ReaderEnv): Reader {
  const listeners = new Set<() => void>();
  let live: Live | null = null;
  let failure: { owner: ReadOwner; message: string } | null = null;
  let token = 0;
  let snapshot: ReadState = { kind: "idle" };

  function snapshotOf(): ReadState {
    if (live !== null) {
      const segment = live.segments[live.index];

      if (segment !== undefined) {
        return {
          kind: "reading",
          phase: live.paused ? "paused" : "speaking",
          owner: live.owner,
          index: live.index,
          total: live.segments.length,
          segment,
        };
      }
    }

    return failure === null ? { kind: "idle" } : { kind: "failed", ...failure };
  }

  /* a stable object between changes, for useSyncExternalStore */
  function notify(): void {
    snapshot = snapshotOf();
    listeners.forEach((listener) => listener());
  }

  function release(): void {
    live?.handle.cancel();
    live = null;
  }

  function fail(owner: ReadOwner, message: string): void {
    release();
    failure = { owner, message };
    notify();
  }

  function speakCurrent(): void {
    const synth = env.synth();

    if (live === null || synth === null) {
      return;
    }

    const mine = (token += 1);
    const text = live.segments[live.index]?.text ?? "";
    const { owner } = live;

    live.token = mine;
    live.stale = false;

    try {
      live.handle = synth.speak(text, env.rate(), {
        onEnd: () => (live?.token === mine ? advance() : undefined),
        onError: (error) => (live?.token === mine ? fail(owner, error.message) : undefined),
      });
    } catch (error) {
      fail(owner, error instanceof Error ? error.message : "The voice could not start");
    }
  }

  function advance(): void {
    if (live === null) {
      return;
    }

    if (live.index + 1 >= live.segments.length) {
      live = null;
      notify();
      return;
    }

    live.index += 1;
    speakCurrent();
    notify();
  }

  return {
    state: () => snapshot,
    subscribe(listener) {
      listeners.add(listener);

      return () => listeners.delete(listener);
    },
    start(owner, segments) {
      const synth = env.synth();

      release();
      failure = null;

      if (synth === null) {
        fail(owner, "Reading aloud is not available here");
        return;
      }

      const availability = synth.availability();

      if (availability.kind === "none") {
        fail(owner, availability.message);
        return;
      }

      if (segments.length === 0) {
        fail(owner, "There is nothing to read in this reply");
        return;
      }

      live = {
        owner,
        segments,
        index: 0,
        handle: { pause() {}, resume() {}, cancel() {} },
        paused: false,
        stale: false,
        token: 0,
      };
      speakCurrent();
      notify();
    },
    fail,
    pause() {
      if (live !== null && !live.paused) {
        live.handle.pause();
        live.paused = true;
        notify();
      }
    },
    resume() {
      if (live === null || !live.paused) {
        return;
      }

      live.paused = false;

      if (live.stale) {
        live.handle.cancel();
        speakCurrent();
      } else {
        live.handle.resume();
      }

      notify();
    },
    next() {
      if (live === null) {
        return;
      }

      live.handle.cancel();
      live.paused = false;
      advance();
    },
    stop() {
      if (live === null && failure === null) {
        return;
      }

      release();
      failure = null;
      notify();
    },
    restartAtNewSpeed() {
      if (live === null) {
        return;
      }

      if (live.paused) {
        live.stale = true;
        return;
      }

      live.handle.cancel();
      speakCurrent();
    },
  };
}
