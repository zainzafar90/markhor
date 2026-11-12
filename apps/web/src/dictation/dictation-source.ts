import { injectedRecognizer } from "./offer/dictation-injected.ts";
import { isTouchOnly } from "../file-links/touch-device.ts";
import { browserMaker, browserRecognizer, type BrowserRecognition } from "./dictation-browser.ts";
import type { Recognizer } from "./dictation-recognizer.ts";
import { shellDictation, shellRecognizer, type ShellDictation } from "./dictation-shell.ts";

export type SourceEnv = {
  injected: Recognizer | null;
  shell: ShellDictation | null;
  browser: (() => BrowserRecognition) | null;
  touchOnly: boolean;
};

/* app first, then opted-in browser */
export function chooseRecognizer(
  env: SourceEnv,
  settings: { browserSpeech: boolean },
): Recognizer | null {
  if (env.injected) {
    return env.injected;
  }

  if (env.shell) {
    return shellRecognizer(env.shell);
  }

  if (settings.browserSpeech && env.browser && !env.touchOnly) {
    return browserRecognizer(env.browser);
  }

  return null;
}

export function pickRecognizer(settings: { browserSpeech: boolean }): Recognizer | null {
  return chooseRecognizer(
    {
      injected: injectedRecognizer(),
      shell: shellDictation(),
      browser: browserMaker(),
      touchOnly: isTouchOnly(),
    },
    settings,
  );
}

/* a phone may use the opted-in browser recognizer */
export function pickVoiceRecognizer(settings: { browserSpeech: boolean }): Recognizer | null {
  return chooseRecognizer(
    {
      injected: injectedRecognizer(),
      shell: shellDictation(),
      browser: browserMaker(),
      touchOnly: false,
    },
    settings,
  );
}
