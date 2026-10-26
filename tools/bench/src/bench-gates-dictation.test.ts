import assert from "node:assert/strict";
import { test } from "node:test";

import { dictationGates } from "./bench-gates-dictation.ts";
import type { DictationResult } from "./scenario-dictation.ts";

const TAKES = 10;

function result(over: Partial<DictationResult> = {}): DictationResult {
  return {
    pressToListening: Array.from({ length: TAKES }, () => 40),
    releaseToText: Array.from({ length: TAKES }, () => 60),
    partials: { changes: 24, sent: 150, windowMs: 3_000 },
    longTasks: [],
    keys: Array.from({ length: 20 }, () => ({ rawMs: 20, alignedMs: 6 })),
    idleBefore: { starts: 0, languages: 0, listeners: 0, ticks: 0 },
    idleAfter: { starts: TAKES + 2, languages: 0, listeners: 0, ticks: 0 },
    draftKept: true,
    ...over,
  };
}

function failing(over: Partial<DictationResult>): string[] {
  return dictationGates(result(over), TAKES)
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);
}

test("a healthy page passes every S27 gate", () => {
  assert.deepEqual(failing({}), []);
});

test("more than 10 partial updates a second fails the render budget", () => {
  const names = failing({ partials: { changes: 90, sent: 150, windowMs: 3_000 } });

  assert.equal(names.length, 1);
  assert.match(names[0] ?? "", /Partial text updates/);
});

test("a slow Listening or a slow final text fails its own gate", () => {
  assert.match(failing({ pressToListening: [350, 40] }).join(), /Listening/);
  assert.match(failing({ releaseToText: [900, 40] }).join(), /Release/);
});

test("a long task during a take fails", () => {
  assert.match(failing({ longTasks: [{ start: 1, duration: 120 }] }).join(), /Long tasks/);
});

test("a tick still running while idle fails the idle-cost gate", () => {
  const idleAfter = { starts: TAKES + 2, languages: 0, listeners: 0, ticks: 1 };

  assert.match(failing({ idleAfter }).join(), /while idle/);
});

test("a language lookup before any press fails the idle-cost gate", () => {
  const idleBefore = { starts: 0, languages: 1, listeners: 0, ticks: 0 };

  assert.match(failing({ idleBefore }).join(), /while idle/);
});

test("speech lost after typing on mid-take fails", () => {
  assert.match(failing({ draftKept: false }).join(), /draft typed on/);
});

test("slow keystrokes with the mic mounted fail the S11 path", () => {
  const keys = Array.from({ length: 20 }, () => ({ rawMs: 40, alignedMs: 30 }));

  assert.match(failing({ keys }).join(), /Keystroke/);
});
