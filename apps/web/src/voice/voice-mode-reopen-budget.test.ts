import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeClock } from "../dictation/dictation-take-fixture.ts";
import { reopening } from "./voice-mode-reopen.ts";
import { fakeMic } from "./voice-mode-take-fixture.ts";

test("one listen never silently reopens the recognizer more than three times", () => {
  const clock = fakeClock();
  const mic = fakeMic();

  reopening(mic.recognizer, clock.now).start({ language: null }, () => undefined);
  mic.open();

  for (let end = 0; end < 10; end += 1) {
    clock.advance(1_000);
    mic.emit({ kind: "final", text: "" });
  }

  assert.equal(mic.counts.starts, 4);
});
