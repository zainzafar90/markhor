import type { Recognizer, TakeHandle } from "../dictation/dictation-recognizer.ts";

const WORDS: readonly string[] = "add a test for the empty draft case and run it again".split(" ");
const OPEN_MS = 50;
const BEAT_MS = 100;
const BEATS_PER_WORD = 3;
const FINAL_MS = 80;

type Timers = {
  later(fn: () => void, ms: number): () => void;
  every(fn: () => void, ms: number): () => void;
};

const browserTimers: Timers = {
  later(fn, ms) {
    const id = setTimeout(fn, ms);

    return () => clearTimeout(id);
  },
  every(fn, ms) {
    const id = setInterval(fn, ms);

    return () => clearInterval(id);
  },
};

/* mock mode only: speaks a script, no microphone is touched */
export function mockRecognizer(
  options: { words?: readonly string[] } & Partial<Timers> = {},
): Recognizer {
  const words = options.words ?? WORDS;
  const timers: Timers = { ...browserTimers, ...options };

  return {
    kind: "mock",
    levels: true,
    start(_start, emit): TakeHandle {
      let spoken = 0;
      let beats = 0;
      let stopBeat: (() => void) | null = null;
      let stopOpen: (() => void) | null = null;
      let stopFinal: (() => void) | null = null;
      const clear = (): void => {
        stopBeat?.();
        stopOpen?.();
        stopFinal?.();
      };

      stopOpen = timers.later(() => {
        emit({ kind: "listening" });
        stopBeat = timers.every(() => {
          beats += 1;
          emit({ kind: "level", level: Math.abs(Math.sin(beats / 2)) });

          if (beats % BEATS_PER_WORD === 0 && spoken < words.length) {
            spoken += 1;
            emit({ kind: "partial", text: words.slice(0, spoken).join(" ") });
          }
        }, BEAT_MS);
      }, OPEN_MS);

      return {
        stop() {
          stopBeat?.();
          stopFinal = timers.later(
            () => emit({ kind: "final", text: words.slice(0, spoken).join(" ") }),
            FINAL_MS,
          );
        },
        cancel() {
          clear();
          return Promise.resolve(true);
        },
      };
    },
  };
}
