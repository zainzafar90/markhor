import type { MicClaims } from "../voice/voice-mode-mic.ts";
import type { Recognizer, TakeHandle } from "./dictation-recognizer.ts";

const BUSY = { reason: "busy", message: "Voice mode is using the microphone" } as const;

const NO_CAPTURE: TakeHandle = { stop() {}, cancel: () => Promise.resolve(true) };

/* the claim lasts from start until capture closes */
export function claimingMic(inner: Recognizer, claims: MicClaims): Recognizer {
  return {
    kind: inner.kind,
    levels: inner.levels,
    start(options, emit): TakeHandle {
      const release = claims.claim("dictation");

      if (release === null) {
        emit({ kind: "failed", failure: BUSY });

        return NO_CAPTURE;
      }

      let handle: TakeHandle | null = null;
      const releaseWhenClosed = (): void => {
        if (handle?.closed === undefined) {
          release();

          return;
        }

        handle.closed.then(release, release);
      };

      try {
        handle = inner.start(options, (event) => {
          if (event.kind === "final") {
            release();
          }

          if (event.kind === "failed") {
            releaseWhenClosed();
          }

          emit(event);
        });

        const started = handle;

        return {
          closed: started.closed,
          stop: () => started.stop(),
          cancel() {
            const closing = started.cancel();

            closing.then((closedNow) => (closedNow ? release() : releaseWhenClosed()), release);

            return closing;
          },
        };
      } catch (error) {
        release();
        throw error;
      }
    },
  };
}
