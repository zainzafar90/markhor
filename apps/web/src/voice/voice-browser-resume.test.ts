import assert from "node:assert/strict";
import { test } from "node:test";

import { realBrowserSpeech } from "./voice-synth-browser-api.ts";

class Utterance extends EventTarget {
  voice: object | null = null;
  rate = 1;
  lang = "";
}

class Synthesis {
  paused = false;

  getVoices() {
    return [{ voiceURI: "local", lang: "en", localService: true, default: true }];
  }

  speak(): void {}

  pause(): void {
    this.paused = true;
  }

  resume(): void {
    this.paused = false;
  }

  cancel(): void {}
}

test("Pause Stop Read unpauses browser synthesis before the next utterance", () => {
  const synthesis = new Synthesis();

  Object.assign(globalThis, {
    window: { speechSynthesis: synthesis, SpeechSynthesisUtterance: Utterance },
    SpeechSynthesis: Synthesis,
    SpeechSynthesisUtterance: Utterance,
  });

  try {
    const speech = realBrowserSpeech();

    assert.ok(speech);

    const first = speech.speak(
      { text: "one", voiceId: "local", rate: 1, lang: null },
      { onEnd() {}, onError() {} },
    );

    first.pause();
    first.cancel();
    speech.speak(
      { text: "two", voiceId: "local", rate: 1, lang: null },
      { onEnd() {}, onError() {} },
    );

    assert.equal(synthesis.paused, false);
  } finally {
    for (const key of ["window", "SpeechSynthesis", "SpeechSynthesisUtterance"]) {
      Reflect.deleteProperty(globalThis, key);
    }
  }
});
