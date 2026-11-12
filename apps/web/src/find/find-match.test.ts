import assert from "node:assert/strict";
import { test } from "node:test";

import { countMatches, findWords, matchSpans, phrasePattern, settleMs } from "./find-match.ts";

test("a one-letter query waits longer before asking the server", () => {
  assert.equal(settleMs(" s ", 60), 240);
  assert.equal(settleMs("se", 60), 60);
});

test("a query after a slow key settles quickly; fast typing waits", () => {
  assert.equal(settleMs("se", 60, 20, 90), 20);
  assert.equal(settleMs("se", 60, 20, 30), 60);
  assert.equal(settleMs(" s ", 60, 20, 90), 240);
});

function count(text: string, query: string): number {
  return countMatches(text, phrasePattern(findWords(query)));
}

test("words split on symbols and lowercase like the server", () => {
  assert.deepEqual(findWords('Queue.filter("Item") — ok'), ["queue", "filter", "item", "ok"]);
  assert.deepEqual(findWords("**"), []);
});

test("case folding agrees with the server's counts", () => {
  assert.equal(count("ΛΟΓΟΣ and λογος", "λογοσ"), 2);
  assert.equal(count("ΣΑΣ", "σας"), 1);
  assert.equal(count("İstanbul", "i"), 0);
  assert.equal(count("ſun Sun", "sun"), 2);
  assert.equal(count("µm μm", "μm"), 2);
  assert.equal(count("Straße", "STRASSE"), 0);
});

test("curly and straight quotes split words alike", () => {
  assert.equal(count("don’t stop, don't go", "don't"), 2);
  assert.equal(count("don't", "don’t"), 1);
});

test("a single word matches word starts, ignoring case", () => {
  assert.equal(count("Queue the queued QUEUE; requeue", "queue"), 3);
});

test("a phrase needs whole adjacent words, the last a prefix", () => {
  assert.equal(count("turn 2, turn 20, turn-2 and turns 2", "turn 2"), 3);
  assert.equal(count("filter queue", "queue filter"), 0);
  assert.equal(count("queue.filter(x)", "queue.filter"), 1);
});

test("regex syntax in the query stays plain text", () => {
  assert.equal(count("say a or b", '"a" OR *'), 1);
  assert.equal(count("anything", ".*"), 0);
});

test("spans point into the original text and never overlap", () => {
  assert.deepEqual(matchSpans("a a a a", phrasePattern(findWords("a a"))), [
    { start: 0, end: 3 },
    { start: 4, end: 7 },
  ]);
  assert.deepEqual(matchSpans("ÜNÏ ünïcode", phrasePattern(findWords("ünï"))), [
    { start: 0, end: 3 },
    { start: 4, end: 7 },
  ]);
});
