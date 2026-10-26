import type { ReadOwner, Reader } from "./voice-reader-types.ts";
import type { SpeakOutcome } from "./voice-mode-types.ts";
import type { Segment } from "./voice-speakable.ts";

let speeches = 0;

/* voice mode speaks through read aloud's one reader; no second speaker */
export function speakerOn(
  reader: Reader,
): (
  conversationId: string,
  lines: readonly Segment[],
  done: (outcome: SpeakOutcome) => void,
) => () => void {
  return (conversationId, lines, done) => {
    speeches += 1;

    const owner: ReadOwner = { conversationId, runId: `voice-mode-${speeches}` };
    let finished = false;
    const mine = (): boolean => {
      const state = reader.state();

      return state.kind !== "idle" && state.owner.runId === owner.runId;
    };
    const stopWatching = reader.subscribe(() => {
      const state = reader.state();

      if (finished || (state.kind === "reading" && mine())) {
        return;
      }

      finished = true;
      stopWatching();

      if (state.kind === "failed" && mine()) {
        reader.stop();
        done({ kind: "failed", message: state.message });
        return;
      }

      done({ kind: "ended" });
    });

    reader.start(owner, lines);

    return () => {
      if (finished) {
        return;
      }

      finished = true;
      stopWatching();

      if (mine()) {
        reader.stop();
      }
    };
  };
}
