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

/* mock mode puts a fake recognizer here */
let injected: Recognizer | null = null;

export function injectRecognizer(recognizer: Recognizer | null): void {
  injected = recognizer;
}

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
    { injected, shell: shellDictation(), browser: browserMaker(), touchOnly: isTouchOnly() },
    settings,
  );
}

/* voice mode: the opted-in browser recognizer is allowed on a phone too */
export function pickVoiceRecognizer(settings: { browserSpeech: boolean }): Recognizer | null {
  return chooseRecognizer(
    { injected, shell: shellDictation(), browser: browserMaker(), touchOnly: false },
    settings,
  );
}
