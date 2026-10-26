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

      try {
        const handle = inner.start(options, (event) => {
          if (event.kind === "final" || event.kind === "failed") {
            release();
          }

          emit(event);
        });

        return {
          stop: () => handle.stop(),
          cancel() {
            const closing = handle.cancel();

            closing.then(release, release);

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
