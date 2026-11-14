import assert from "node:assert/strict";
import { test } from "node:test";

import { REDUCED_WORD, startOf, STATUS_WORDS, statusWord, WORD_MS } from "./status-word.ts";

const BANNED = ["Pondering", "Noodling", "Musing", "Imagining", "Deliberating"];

test("the list has no words from Claude's own", () => {
  assert.ok(STATUS_WORDS.length >= 10 && STATUS_WORDS.length <= 12);

  for (const banned of BANNED) {
    assert.ok(!(STATUS_WORDS as readonly string[]).includes(banned));
  }
});

test("starts match the phone's FNV-1a vectors", () => {
  assert.equal(startOf("t"), 11);
  assert.equal(startOf("a"), 4);
  assert.equal(startOf("cmd-1"), 5);
  assert.equal(startOf("turn-0"), 3);
  assert.equal(startOf("turn-1"), 8);
});

test("a turn always starts on the same word", () => {
  assert.equal(statusWord("a", 0, false), statusWord("a", 0, false));
  assert.equal(statusWord("a", 0, false), "Foraging…");
});

test("the word changes every 2800 ms in list order and wraps", () => {
  const at = startOf("t");

  assert.equal(statusWord("t", 2_799, false), statusWord("t", 0, false));

  for (let step = 0; step <= 13; step += 1) {
    const want = `${STATUS_WORDS[(at + step) % STATUS_WORDS.length]}…`;

    assert.equal(statusWord("t", step * WORD_MS, false), want);
  }
});

test("turns differ in where they start", () => {
  const starts = new Set(Array.from({ length: 40 }, (_, n) => statusWord(`turn-${n}`, 0, false)));

  assert.ok(starts.size > 6);
});

test("reduced motion keeps one word", () => {
  assert.equal(statusWord("t", WORD_MS * 3, true), `${REDUCED_WORD}…`);
  assert.equal(REDUCED_WORD, "Working");
});
