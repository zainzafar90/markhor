import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { voiceModeGates } from "./bench-gates-voice-mode.ts";
import type { VoiceModeResult } from "./scenario-voice-mode.ts";

function measured(overrides: Partial<VoiceModeResult> = {}): VoiceModeResult {
  return {
    sendAfterWindowMs: Array.from({ length: 10 }, () => 20),
    firstWordMs: Array.from({ length: 10 }, () => 40),
    idle: { starts: 0, speaks: 0, listeners: 0 },
    loopClosed: true,
    talkingNotSent: true,
    escapeClosedMic: true,
    hiddenClosedMic: true,
    ...overrides,
  };
}

const failing = (overrides: Partial<VoiceModeResult>): string[] =>
  voiceModeGates(measured(overrides))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);

describe("voice mode gates", () => {
  it("pass for a healthy run", () => {
    assert.deepEqual(failing({}), []);
  });

  it("fail when the message posts more than 300 ms after the edit window at p95", () => {
    const slow = Array.from({ length: 20 }, (_, index) => (index < 18 ? 20 : 900));

    assert.deepEqual(failing({ sendAfterWindowMs: slow }), [
      "Voice mode: edit window end to message posted, p95",
    ]);
  });

  it("fail when the first word comes more than 400 ms after the reply finished at p95", () => {
    const slow = Array.from({ length: 20 }, (_, index) => (index < 18 ? 40 : 900));

    assert.deepEqual(failing({ firstWordMs: slow }), [
      "Voice mode: reply finished to first spoken word, p95",
    ]);
  });

  it("fail when no loop ran, so an empty run cannot pass", () => {
    assert.equal(failing({ sendAfterWindowMs: [], firstWordMs: [] }).length, 2);
  });

  it("fail when the mic, the voice or a listener is alive while voice mode is off", () => {
    assert.deepEqual(failing({ idle: { starts: 1, speaks: 0, listeners: 0 } }), [
      "Voice mode off: mic starts, speech calls and listeners",
    ]);
    assert.equal(failing({ idle: { starts: 0, speaks: 0, listeners: 2 } }).length, 1);
  });

  it("fail when the loop does not reopen the mic, or words are sent while talking", () => {
    assert.deepEqual(failing({ loopClosed: false }), [
      "A spoken turn is sent, read aloud, then the mic opens again",
    ]);
    assert.deepEqual(failing({ talkingNotSent: false }), ["Words that keep coming are not sent"]);
  });

  it("fail when Escape or a hidden page leaves the mic open", () => {
    assert.deepEqual(failing({ escapeClosedMic: false }), [
      "Escape ends voice mode and closes the mic",
    ]);
    assert.deepEqual(failing({ hiddenClosedMic: false }), [
      "Hiding the page closes the mic and ends voice mode",
    ]);
  });
});
