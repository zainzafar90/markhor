import type { Recognizer, RecognizerEvent, TakeHandle } from "../dictation/dictation-recognizer.ts";

export type FakeMic = {
  recognizer: Recognizer;
  counts: { starts: number; stops: number; cancels: number };
  /* events reach the newest start only */
  emit(event: RecognizerEvent): void;
  open(): void;
  say(text: string): void;
};

/* a microphone the test drives by hand */
export function fakeMic(options: { failStart?: Error } = {}): FakeMic {
  const counts = { starts: 0, stops: 0, cancels: 0 };
  let sink: ((event: RecognizerEvent) => void) | null = null;
  const handle: TakeHandle = {
    stop: () => void (counts.stops += 1),
    cancel: () => void (counts.cancels += 1),
  };
  const emit = (event: RecognizerEvent): void => sink?.(event);

  return {
    counts,
    emit,
    open: () => emit({ kind: "listening" }),
    say: (text) => emit({ kind: "partial", text }),
    recognizer: {
      kind: "mock",
      levels: true,
      start(_options, onEvent) {
        if (options.failStart) {
          throw options.failStart;
        }

        counts.starts += 1;
        sink = onEvent;

        return handle;
      },
    },
  };
}
