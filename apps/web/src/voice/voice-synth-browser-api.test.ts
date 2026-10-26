import assert from "node:assert/strict";
import { test } from "node:test";

import { realBrowserSpeech } from "./voice-synth-browser-api.ts";

function Utterance(): void {}

test("a browser with a speech object but no SpeechSynthesis constructor reports no speech", () => {
  const scope = { speechSynthesis: {}, SpeechSynthesisUtterance: Utterance };

  assert.equal(realBrowserSpeech(scope), null);
});

test("a browser with no speech API at all reports no speech", () => {
  assert.equal(realBrowserSpeech({}), null);
});
