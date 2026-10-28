import assert from "node:assert/strict";
import { test } from "node:test";

import {
  CONFIRM_MS,
  IDLE_MS,
  listenVerdict,
  SILENCE_MS,
  voiceOnline,
  SPEAK_CAP_SECONDS,
} from "./voice-mode-rules.ts";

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

test("the cap is ninety seconds", () => {
  assert.equal(SPEAK_CAP_SECONDS, 90);
});

test("only a live connection counts as online, so a reconnecting send is warned about", () => {
  assert.equal(voiceOnline("connected"), true);
  assert.equal(voiceOnline("reconnecting"), false);
  assert.equal(voiceOnline("connecting"), false);
  assert.equal(voiceOnline("offline"), false);
});
