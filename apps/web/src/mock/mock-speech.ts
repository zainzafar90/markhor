import type { Synthesizer } from "../voice/voice-synth-types.ts";

const WORD_MS = 280;
const MIN_MS = 120;

export type SpokenLog = { text: string; rate: number }[];

type Options = {
  later?(fn: () => void, ms: number): () => void;
  now?(): number;
  /* what was asked of the voice, for the page to show or a test to read */
  log?: SpokenLog;
};

function durationOf(text: string, rate: number): number {
  const words = text.split(/\s+/).filter((word) => word !== "").length;

  return Math.max(MIN_MS, (words * WORD_MS) / rate);
}

function browserLater(fn: () => void, ms: number): () => void {
  const id = setTimeout(fn, ms);

  return () => clearTimeout(id);
}

/* mock mode only: no speaker is touched, time stands in for speech */
export function mockSynthesizer(options: Options = {}): Synthesizer {
  const later = options.later ?? browserLater;
  const now = options.now ?? Date.now;

  return {
    kind: "mock",
    availability: () => ({ kind: "ready" }),
    subscribe: () => () => {},
    speak(text, rate, events) {
      let remaining = durationOf(text, rate);
      let startedAt = now();
      let stopTimer: (() => void) | null = null;
      const run = (): void => {
        startedAt = now();
        stopTimer = later(() => events.onEnd(), remaining);
      };

      options.log?.push({ text, rate });
      run();

      return {
        pause() {
          stopTimer?.();
          remaining = Math.max(0, remaining - (now() - startedAt));
        },
        resume: run,
        cancel() {
          stopTimer?.();
        },
      };
    },
  };
}
