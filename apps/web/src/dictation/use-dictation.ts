import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useState,
  useSyncExternalStore,
  type RefObject,
} from "react";

import type { ComposerText } from "../composer/use-composer-text.ts";
import type { Combo } from "../shortcuts/shortcut-combo.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import { micClaims } from "../voice/voice-mode-mic.ts";
import { newTake } from "./dictation-composer-take.ts";
import { mayRefocus } from "./dictation-deliver.ts";
import { claimingMic } from "./dictation-mic-claim.ts";
import { holdKeyAction } from "./dictation-hold-key.ts";
import type { Anchor } from "./dictation-insert.ts";
import type { Recognizer } from "./dictation-recognizer.ts";
import { pickRecognizer } from "./dictation-source.ts";
import type { TakeController, TakeState } from "./dictation-take-types.ts";
import { useDictationSettings } from "./use-dictation-settings.ts";
import { useTakeWindowKeys } from "./use-take-window-keys.ts";

export type Dictation = {
  /* null: no way to recognise speech here */
  recognizer: Recognizer | null;
  state: TakeState;
  /* where the latest take began */
  anchor(): Anchor | null;
  controller: TakeController;
  combo: Combo | null;
  showMic: boolean;
  /* voice mode holds the microphone */
  voiceHasMic: boolean;
};

/* bound keys in the box start a take */
function useHoldKey(
  controller: TakeController,
  combo: Combo | null,
  input: RefObject<HTMLTextAreaElement | null>,
  ready: boolean,
): void {
  useEffect(() => {
    const box = input.current;

    if (box === null || combo === null || !ready) {
      return;
    }

    const onKeyDown = (event: KeyboardEvent): void => {
      const action = event.isComposing ? "none" : holdKeyAction("keydown", event, combo);

      if (action !== "none") {
        event.preventDefault();
      }

      if (action === "press") {
        controller.press("key");
      }
    };

    box.addEventListener("keydown", onKeyDown);
    return () => box.removeEventListener("keydown", onKeyDown);
  }, [input, combo, controller, ready]);
}

export function useDictation(draft: ComposerText, conversationId: string): Dictation {
  const { settings } = useDictationSettings();
  const { bindings } = useShortcutBindings();
  const combo = bindings.get("dictation.hold") ?? null;
  const recognizer = useMemo(() => {
    const picked = pickRecognizer({ browserSpeech: settings.browserSpeech });

    return picked === null ? null : claimingMic(picked, micClaims);
  }, [settings.browserSpeech]);
  const [{ controller, attach, anchor }] = useState(newTake);
  const state = useSyncExternalStore(controller.subscribe, controller.get);
  const voiceHasMic = useSyncExternalStore(micClaims.subscribe, micClaims.owner) === "voice";

  useLayoutEffect(() =>
    attach({
      recognizer,
      language: settings.language,
      input: draft.input,
      target: {
        conversationId,
        read: draft.read,
        set: draft.set,
        focus() {
          const input = draft.input.current;

          if (mayRefocus(document.activeElement, input, document.body)) {
            input?.focus();
          }
        },
      },
    }),
  );
  useEffect(() => () => controller.dispose(), [controller]);
  useHoldKey(controller, combo, draft.input, recognizer !== null && !voiceHasMic);
  useTakeWindowKeys(controller, combo);

  return { recognizer, state, anchor, controller, combo, showMic: settings.showMic, voiceHasMic };
}
