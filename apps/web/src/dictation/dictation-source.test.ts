import assert from "node:assert/strict";
import { test } from "node:test";

import type { Recognizer } from "./dictation-recognizer.ts";
import type { ShellDictation } from "./dictation-shell.ts";
import { chooseRecognizer, type SourceEnv } from "./dictation-source.ts";

const shell: ShellDictation = {
  start: () => Promise.resolve(1),
  stop: () => Promise.resolve(),
  cancel: () => Promise.resolve(),
  languages: () => Promise.resolve([]),
  openSettings: () => Promise.resolve(),
  subscribe: () => () => {},
};

const mock: Recognizer = {
  kind: "mock",
  levels: true,
  start: () => ({ stop() {}, cancel: () => Promise.resolve(true) }),
};

/* never started here; only its presence matters */
const make = (): never => {
  throw new Error("no browser in this test");
};

function env(over: Partial<SourceEnv>): SourceEnv {
  return { injected: null, shell: null, browser: null, touchOnly: false, ...over };
}

test("the desktop app uses on-device recognition and never the browser's", () => {
  const picked = chooseRecognizer(env({ shell, browser: make }), { browserSpeech: true });

  assert.equal(picked?.kind, "desktop");
});

test("a plain browser has no mic until browser speech is switched on", () => {
  assert.equal(chooseRecognizer(env({ browser: make }), { browserSpeech: false }), null);
  assert.equal(chooseRecognizer(env({ browser: make }), { browserSpeech: true })?.kind, "browser");
});

test("a browser with no speech API gets no mic even when opted in", () => {
  assert.equal(chooseRecognizer(env({ browser: null }), { browserSpeech: true }), null);
});

test("a phone leaves dictation to its keyboard mic", () => {
  const phone = env({ browser: make, touchOnly: true });

  assert.equal(chooseRecognizer(phone, { browserSpeech: true }), null);
});

test("a test recognizer wins over everything", () => {
  const picked = chooseRecognizer(env({ injected: mock, shell }), { browserSpeech: false });

  assert.equal(picked?.kind, "mock");
});
