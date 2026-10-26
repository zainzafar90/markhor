import type { RefObject } from "react";

import { deliverSpeech, type DraftTarget, type TakeContext } from "./dictation-deliver.ts";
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
export type LiveSlot = { live: Live | null };

export type ComposerTake = {
  controller: TakeController;
  /* returns the detach for when the composer unmounts */
  attach(live: Live): () => void;
};

export function newTake(): ComposerTake {
  const slot: LiveSlot = { live: null };

  return {
    controller: createComposerTake(slot),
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
export function createComposerTake(slot: LiveSlot): TakeController {
  return createTakeController<TakeContext>({
    recognizer: () => slot.live?.recognizer ?? null,
    language: () => slot.live?.language ?? null,
    begin() {
      if (slot.live === null) {
        throw new Error("dictation began without a composer");
      }

      return captureContext(slot.live);
    },
    finish: (done) => deliverSpeech(done, slot.live?.target ?? null),
    now: () => performance.now(),
    later(fn, ms) {
      const id = setTimeout(fn, ms);

      return () => clearTimeout(id);
    },
    every(fn, ms) {
      const id = setInterval(fn, ms);

      return () => clearInterval(id);
    },
  });
}
