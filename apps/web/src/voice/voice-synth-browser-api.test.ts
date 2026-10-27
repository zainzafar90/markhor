import assert from "node:assert/strict";
import { test } from "node:test";

import { realBrowserSpeech } from "./voice-synth-browser-api.ts";

function Utterance(): void {}

function withWindow(scope: object, check: () => void): void {
  Object.defineProperty(globalThis, "window", { value: scope, configurable: true });

  try {
    check();
  } finally {
    Reflect.deleteProperty(globalThis, "window");
  }
}

test("a browser with a speech object but no SpeechSynthesis constructor reports no speech", () => {
  const scope = { speechSynthesis: {}, SpeechSynthesisUtterance: Utterance };

  withWindow(scope, () => assert.equal(realBrowserSpeech(), null));
});

test("a browser with no speech API at all reports no speech", () => {
  withWindow({}, () => assert.equal(realBrowserSpeech(), null));
});
