import assert from "node:assert/strict";
import { test } from "node:test";

import {
  DICTATION_DEFAULTS,
  isLanguageTag,
  loadDictationSettings,
  saveDictationSettings,
} from "./dictation-settings.ts";

function memory(initial?: string): Pick<Storage, "getItem" | "setItem" | "removeItem"> {
  const data = new Map<string, string>();

  if (initial !== undefined) {
    data.set("markhor.dictation", initial);
  }

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

test("by default the mic shows, browser speech is off and the language is the system's", () => {
  const loaded = loadDictationSettings(memory());

  assert.deepEqual(loaded.settings, {
    showMic: true,
    browserSpeech: false,
    language: null,
  });
  assert.deepEqual(loaded.problems, []);
  assert.deepEqual(loaded.settings, DICTATION_DEFAULTS);
});

test("browser speech stays off unless it was switched on", () => {
  const storage = memory();

  assert.equal(
    saveDictationSettings(storage, { ...DICTATION_DEFAULTS, browserSpeech: true }),
    true,
  );
  assert.equal(loadDictationSettings(storage).settings.browserSpeech, true);
  assert.equal(
    loadDictationSettings(memory(JSON.stringify({ browserSpeech: "yes" }))).settings.browserSpeech,
    false,
  );
});

test("a saved choice survives a reload", () => {
  const storage = memory();

  saveDictationSettings(storage, { showMic: false, browserSpeech: false, language: "de-DE" });

  assert.deepEqual(loadDictationSettings(storage).settings, {
    showMic: false,
    browserSpeech: false,
    language: "de-DE",
  });
});

test("a bad field is reported and only that field falls back", () => {
  const loaded = loadDictationSettings(
    memory(JSON.stringify({ showMic: false, browserSpeech: 3, language: "en US; rm -rf" })),
  );

  assert.equal(loaded.settings.showMic, false);
  assert.equal(loaded.settings.browserSpeech, false);
  assert.equal(loaded.settings.language, null);
  assert.deepEqual(loaded.problems.toSorted(), ["browserSpeech", "language"]);
});

test("a language is a plain tag before it can reach the app", () => {
  assert.equal(isLanguageTag("en-GB"), true);
  assert.equal(isLanguageTag("zh-Hans-CN"), true);
  assert.equal(isLanguageTag("en_GB"), false);
  assert.equal(isLanguageTag("<script>"), false);
  assert.equal(isLanguageTag(""), false);
});

test("text that is not JSON is reported and the defaults apply", () => {
  const loaded = loadDictationSettings(memory("{nope"));

  assert.deepEqual(loaded.settings, DICTATION_DEFAULTS);
  assert.deepEqual(loaded.problems, ["*"]);
});

test("storage that refuses a write says so", () => {
  const blocked = {
    ...memory(),
    setItem: (): void => {
      throw new Error("blocked");
    },
  };

  assert.equal(saveDictationSettings(blocked, DICTATION_DEFAULTS), false);
  assert.equal(saveDictationSettings(null, DICTATION_DEFAULTS), false);
});
