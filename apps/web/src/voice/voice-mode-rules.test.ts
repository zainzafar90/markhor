import assert from "node:assert/strict";
import { test } from "node:test";

import {
  capSegments,
  CONFIRM_MS,
  IDLE_MS,
  listenVerdict,
  SILENCE_MS,
  voiceOnline,
  SPEAK_CAP_SECONDS,
} from "./voice-mode-rules.ts";
import { REST_ON_SCREEN, type Segment } from "./voice-speakable.ts";

const verdict = (over: Partial<Parameters<typeof listenVerdict>[0]>) =>
  listenVerdict({ elapsedMs: 5_000, quietMs: 0, heard: true, silenceMs: SILENCE_MS, ...over });

test("a pause as long as the setting after words is the end of speech", () => {
  assert.equal(verdict({ quietMs: SILENCE_MS }), "end-of-speech");
  assert.equal(verdict({ quietMs: SILENCE_MS - 1 }), "continue");
});

test("a pause with no words yet is never the end of speech", () => {
  assert.equal(verdict({ heard: false, quietMs: 30_000, elapsedMs: 30_000 }), "continue");
});

test("two minutes with no words ends voice mode as idle", () => {
  assert.equal(verdict({ heard: false, elapsedMs: IDLE_MS, quietMs: IDLE_MS }), "idle");
});

test("two minutes of unbroken talking is a cap, not an end of speech", () => {
  assert.equal(verdict({ elapsedMs: IDLE_MS, quietMs: 10 }), "cap");
});

test("the edit window is two seconds and the default pause 1.2 seconds", () => {
  assert.equal(CONFIRM_MS, 2_000);
  assert.equal(SILENCE_MS, 1_200);
});

function piece(words: number, index = 0): Segment {
  return { blockId: "b", blockIndex: index, text: Array(words).fill("word").join(" ") };
}

test("a reply that fits the cap is read whole", () => {
  const reply = [piece(20, 0), piece(20, 1)];

  assert.deepEqual(capSegments(reply, 1), reply);
});

test("a long reply is cut before the cap and says the rest is on screen", () => {
  const reply = Array.from({ length: 40 }, (_, index) => piece(30, index));
  const cut = capSegments(reply, 1);

  assert.ok(cut.length < reply.length);
  assert.equal(cut.at(-1)?.text, REST_ON_SCREEN);
  assert.ok(cut.slice(0, -1).every((each) => each.text.split(" ").length === 30));
});

test("one huge paragraph is cut at a word and says the rest is on screen", () => {
  const cut = capSegments([piece(5_000)], 1);

  assert.equal(cut.length, 2);
  assert.equal(cut[1]?.text, REST_ON_SCREEN);
  assert.ok((cut[0]?.text.split(" ").length ?? 0) < 400);
});

test("a faster voice fits more words under the same cap", () => {
  const reply = Array.from({ length: 40 }, (_, index) => piece(30, index));

  assert.ok(capSegments(reply, 2).length > capSegments(reply, 1).length);
});

test("an empty reply stays empty and gets no on-screen note", () => {
  assert.deepEqual(capSegments([], 1), []);
});

test("the cap is ninety seconds", () => {
  assert.equal(SPEAK_CAP_SECONDS, 90);
});

test("only a live connection counts as online, so a reconnecting send is warned about", () => {
  assert.equal(voiceOnline("connected"), true);
  assert.equal(voiceOnline("reconnecting"), false);
  assert.equal(voiceOnline("connecting"), false);
  assert.equal(voiceOnline("offline"), false);
});
