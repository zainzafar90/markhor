import assert from "node:assert/strict";
import { test } from "node:test";

import { REDUCED_WORD, seedOf, STATUS_WORDS, statusWord, WORD_MS } from "./status-word.ts";

const BANNED = ["Pondering", "Noodling", "Musing", "Imagining", "Deliberating"];

test("the list is single words and avoids Claude's own", () => {
  assert.ok(STATUS_WORDS.length >= 10 && STATUS_WORDS.length <= 12);

  for (const word of STATUS_WORDS) {
    assert.match(word, /^[A-Z][a-z]+$/);
    assert.ok(!BANNED.includes(word));
  }
});

test("the same turn always starts on the same word", () => {
  assert.equal(statusWord("run-1", 0, false), statusWord("run-1", 100, false));
  assert.equal(seedOf("run-1"), seedOf("run-1"));
});

test("words advance in list order every step and wrap", () => {
  const start = seedOf("run-1") % STATUS_WORDS.length;

  for (let step = 0; step < STATUS_WORDS.length * 2; step += 1) {
    const expected = STATUS_WORDS[(start + step) % STATUS_WORDS.length];

    assert.equal(statusWord("run-1", step * WORD_MS, false), `${expected}…`);
  }
});

test("different turns can start on different words", () => {
  const starts = new Set(["a", "b", "c", "d", "e", "f"].map((id) => statusWord(id, 0, false)));

  assert.ok(starts.size > 1);
});

test("reduced motion is the static word", () => {
  assert.equal(statusWord("run-1", 9 * WORD_MS, true), `${REDUCED_WORD}…`);
  assert.equal(REDUCED_WORD, "Working");
});

test("a bad clock stays on the first step", () => {
  assert.equal(statusWord("run-1", -5, false), statusWord("run-1", 0, false));
});
