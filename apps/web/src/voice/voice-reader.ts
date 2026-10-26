import type { ReadOwner, ReadState, Reader, ReaderEnv } from "./voice-reader-types.ts";
import { createReaderGate } from "./voice-reader-gate.ts";
import { snapshotOf, type Live } from "./voice-reader-live.ts";

export function createReader(env: ReaderEnv): Reader {
  const listeners = new Set<() => void>();
  let live: Live | null = null;
  let failure: { owner: ReadOwner; message: string } | null = null;
  let token = 0;
  let request = 0;
  const gate = createReaderGate();
  let snapshot: ReadState = { kind: "idle" };

  /* a stable object between changes, for useSyncExternalStore */
  function notify(): void {
    snapshot = snapshotOf(live, failure);
    listeners.forEach((listener) => listener());
  }

  function release(): void {
    const previous = live;

    live = null;
    previous?.handle.cancel();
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
    live.started = true;

    try {
      live.handle = synth.speak(text, env.rate(), {
        onEnd: () => (live?.token === mine ? advance() : undefined),
        onError: (error) => (live?.token === mine ? fail(owner, error.message) : undefined),
      });
    } catch (error) {
      fail(owner, error instanceof Error ? error.message : "The voice could not start");
    }
  }

  function speakWhenReady(): void {
    const expected = live;
    const mine = (request += 1);

    gate.run(
      () => {
        if (live === expected && live !== null && !live.paused && request === mine) {
          speakCurrent();
        }
      },
      (error) => {
        if (live === expected && live !== null && request === mine) {
          fail(live.owner, error instanceof Error ? error.message : "Microphone could not close");
        }
      },
    );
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
    speakWhenReady();
    notify();
  }

  return {
    state: () => snapshot,
    waitFor: gate.waitFor,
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
        started: false,
        stale: false,
        token: 0,
      };
      notify();
      speakWhenReady();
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

      if (!live.started) {
        speakWhenReady();
      } else if (live.stale) {
        live.handle.cancel();
        speakWhenReady();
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
      speakWhenReady();
    },
  };
}
