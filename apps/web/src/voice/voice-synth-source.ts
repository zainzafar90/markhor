import { loadDictationSettings } from "../dictation/dictation-settings.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { browserSynthesizer } from "./voice-synth-browser.ts";
import { realBrowserSpeech } from "./voice-synth-browser-api.ts";
import { shellSpeech, shellSynthesizer } from "./voice-synth-shell.ts";
import type { Synthesizer } from "./voice-synth-types.ts";

/* mock mode puts a fake voice here */
let injected: Synthesizer | null = null;

export function injectSynthesizer(synth: Synthesizer | null): void {
  injected = synth;
}

let browser: Synthesizer | null | undefined;

function browserOne(): Synthesizer | null {
  if (browser === undefined) {
    const api = realBrowserSpeech();

    browser =
      api === null
        ? null
        : browserSynthesizer({
            api,
            language: () => loadDictationSettings(deviceStorage()).settings.language,
            pageLanguage: () => navigator.language,
          });
  }

  return browser;
}

/* the app's own voice first, then an on-device browser voice */
export function pickSynthesizer(): Synthesizer | null {
  if (injected) {
    return injected;
  }

  const shell = shellSpeech();

  return shell ? shellSynthesizer(shell) : browserOne();
}
