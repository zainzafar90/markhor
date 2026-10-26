import type { Recognizer, RecognizerEvent, TakeHandle } from "../dictation/dictation-recognizer.ts";

/* an engine that ends silently is reopened this often at most */
const MAX_REOPENS = 30;

/* a start that ends sooner than this is a fault, not a pause */
const MIN_OPEN_MS = 500;

function endedQuiet(event: RecognizerEvent): boolean {
  return (
    (event.kind === "final" && event.text.trim() === "") ||
    (event.kind === "failed" && event.failure.reason === "no-speech")
  );
}

/* browsers end a silent listen on their own; the user is still there */
export function reopening(inner: Recognizer, now: () => number): Recognizer {
  return {
    kind: inner.kind,
    levels: inner.levels,
    start(options, emit): TakeHandle {
      let handle: TakeHandle | null = null;
      let openedAt = now();
      let reopens = 0;
      let heard = false;
      let listened = false;
      let stopping = false;
      let closed = false;
      const open = (): void => {
        openedAt = now();
        handle = inner.start(options, relay);
      };
      const mayReopen = (event: RecognizerEvent): boolean =>
        !stopping &&
        !heard &&
        endedQuiet(event) &&
        reopens < MAX_REOPENS &&
        now() - openedAt >= MIN_OPEN_MS;

      function relay(event: RecognizerEvent): void {
        if (closed || (event.kind === "listening" && listened)) {
          return;
        }

        listened ||= event.kind === "listening";
        heard ||= event.kind === "partial" && event.text.trim() !== "";

        if (!mayReopen(event)) {
          emit(event);
          return;
        }

        reopens += 1;

        try {
          open();
        } catch (error) {
          console.warn("zenro: voice mode could not reopen the microphone", error);
          emit({
            kind: "failed",
            failure: {
              reason: "unavailable",
              message: "Voice mode could not reopen the microphone",
            },
          });
        }
      }

      open();

      return {
        stop() {
          stopping = true;
          handle?.stop();
        },
        cancel() {
          closed = true;
          handle?.cancel();
        },
      };
    },
  };
}
