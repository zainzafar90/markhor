import assert from "node:assert/strict";
import { test } from "node:test";

import type { RecognizerEvent } from "../dictation/dictation-recognizer.ts";
import { fakeClock } from "../dictation/dictation-take-fixture.ts";
import { reopening } from "./voice-mode-reopen.ts";
import { fakeMic } from "./voice-mode-take-fixture.ts";

function setup() {
  const clock = fakeClock();
  const mic = fakeMic();
  const seen: RecognizerEvent[] = [];
  const handle = reopening(mic.recognizer, clock.now).start({ language: null }, (event) =>
    seen.push(event),
  );

  return { clock, mic, seen, handle };
}

const quietEnd: RecognizerEvent = {
  kind: "failed",
  failure: { reason: "no-speech", message: "x" },
};

test("an engine that ends with nothing heard is reopened and the end is not reported", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(2_000);
  env.mic.emit(quietEnd);

  assert.equal(env.mic.counts.starts, 2);
  assert.deepEqual(env.seen, [{ kind: "listening" }]);
});

test("an empty final result with nothing heard is reopened too", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(2_000);
  env.mic.emit({ kind: "final", text: "" });

  assert.equal(env.mic.counts.starts, 2);
});

test("the second open does not report listening again, so the tone plays once", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(2_000);
  env.mic.emit(quietEnd);
  env.mic.open();

  assert.equal(env.seen.filter((event) => event.kind === "listening").length, 1);
});

test("an engine that ends at once, again and again, is reported instead of looped on", () => {
  const env = setup();

  env.mic.open();
  env.mic.emit(quietEnd);

  assert.equal(env.mic.counts.starts, 1);
  assert.equal(env.seen.at(-1)?.kind, "failed");
});

test("after thirty reopens the end is reported", () => {
  const env = setup();

  env.mic.open();

  for (let reopen = 0; reopen < 31; reopen += 1) {
    env.clock.advance(1_000);
    env.mic.emit(quietEnd);
  }

  assert.equal(env.mic.counts.starts, 31);
  assert.equal(env.seen.at(-1)?.kind, "failed");
});

test("an end with words heard is reported, never reopened", () => {
  const env = setup();

  env.mic.open();
  env.mic.say("hello");
  env.clock.advance(2_000);
  env.mic.emit({ kind: "final", text: "hello" });

  assert.equal(env.mic.counts.starts, 1);
  assert.equal(env.seen.at(-1)?.kind, "final");
});

test("an end after stop is reported, never reopened", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(2_000);
  env.handle.stop();
  env.mic.emit({ kind: "final", text: "" });

  assert.equal(env.mic.counts.starts, 1);
  assert.equal(env.seen.at(-1)?.kind, "final");
});

test("after cancel nothing is reopened and nothing is reported", () => {
  const env = setup();

  env.mic.open();
  env.clock.advance(2_000);
  env.handle.cancel();
  env.mic.emit(quietEnd);

  assert.equal(env.mic.counts.starts, 1);
  assert.equal(env.mic.counts.cancels, 1);
  assert.deepEqual(env.seen, [{ kind: "listening" }]);
});
