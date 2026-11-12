import { useSyncExternalStore } from "react";

import { isTouchOnly } from "../../file-links/touch-device.ts";
import { browserMaker } from "./dictation-browser-support.ts";
import { injectedRecognizer } from "./dictation-injected.ts";
import { shellDictation } from "./dictation-shell-bridge.ts";
import { recoveredFor, subscribeRecovered } from "../recovery/dictation-recovery.ts";
import { useDictationSettings } from "../use-dictation-settings.ts";

/* same test as pickRecognizer, without loading it */
export function useDictationOffer(conversationId: string): { offered: boolean; showMic: boolean } {
  const { settings } = useDictationSettings();
  const recovered = useSyncExternalStore(
    (listener) => subscribeRecovered(conversationId, listener),
    () => recoveredFor(conversationId),
  );
  const recognizer =
    injectedRecognizer() !== null ||
    shellDictation() !== null ||
    (settings.browserSpeech && browserMaker() !== null && !isTouchOnly());

  return {
    offered: recognizer || recovered.length > 0,
    showMic: recognizer && settings.showMic,
  };
}
