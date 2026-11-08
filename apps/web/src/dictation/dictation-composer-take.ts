import type { RefObject } from "react";

import { browserClock } from "../ui/browser-clock.ts";
import { deliverSpeech, type DraftTarget, type TakeContext } from "./dictation-deliver.ts";
import type { Anchor } from "./dictation-insert.ts";
import type { Recognizer } from "./dictation-recognizer.ts";
import { createTakeController } from "./dictation-take-controller.ts";
import type { TakeController } from "./dictation-take-types.ts";

/* what the mounted composer offers a take */
export type Live = {
  recognizer: Recognizer | null;
  language: string | null;
  target: DraftTarget;
  input: RefObject<HTMLTextAreaElement | null>;
};

/* set while the composer is mounted */
type LiveSlot = { live: Live | null; anchor: Anchor | null };

type ComposerTake = {
  controller: TakeController;
  /* where the latest take began */
  anchor(): Anchor | null;
  /* returns the detach for when the composer unmounts */
  attach(live: Live): () => void;
};

export function newTake(): ComposerTake {
  const slot: LiveSlot = { live: null, anchor: null };

  return {
    controller: createComposerTake(slot),
    anchor: () => slot.anchor,
    attach(live) {
      slot.live = live;

      return () => {
        slot.live = null;
      };
    },
  };
}

function captureContext(live: Live): TakeContext {
  const draft = live.target.read();
  const clamp = (at: number | undefined): number => Math.min(at ?? draft.length, draft.length);
  const box = live.input.current;

  return {
    conversationId: live.target.conversationId,
    anchor: { draft, start: clamp(box?.selectionStart), end: clamp(box?.selectionEnd) },
  };
}

/* take wired to composer; live null unmounted */
function createComposerTake(slot: LiveSlot): TakeController {
  return createTakeController<TakeContext>({
    recognizer: () => slot.live?.recognizer ?? null,
    language: () => slot.live?.language ?? null,
    begin() {
      if (slot.live === null) {
        throw new Error("dictation began without a composer");
      }

      const context = captureContext(slot.live);

      slot.anchor = context.anchor;

      return context;
    },
    finish: (done) => deliverSpeech(done, slot.live?.target ?? null),
    foreground: () => document.visibilityState !== "hidden" && document.hasFocus(),
    ...browserClock,
  });
}
