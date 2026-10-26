import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeClock } from "../dictation/dictation-take-fixture.ts";
import { mockSynthesizer } from "./mock-speech.ts";

function rig() {
  const clock = fakeClock();
  const log: { text: string; rate: number }[] = [];
  const synth = mockSynthesizer({ later: clock.later, now: clock.now, log });
  let ended = 0;
  const events = { onEnd: () => (ended += 1), onError() {} };

  return { clock, log, synth, events, ended: () => ended };
}

test("the fake voice is always ready and never touches a real speaker", () => {
  assert.deepEqual(rig().synth.availability(), { kind: "ready" });
  assert.equal(rig().synth.kind, "mock");
});

test("a spoken piece is logged with its speed and ends after a time that grows with its length", () => {
  const { clock, log, synth, events, ended } = rig();

  synth.speak("one two three four", 1, events);
  assert.deepEqual(log, [{ text: "one two three four", rate: 1 }]);
  clock.advance(100);
  assert.equal(ended(), 0);
  clock.advance(2_000);
  assert.equal(ended(), 1);
});

test("a faster speed ends the piece sooner", () => {
  const slow = rig();
  const fast = rig();

  slow.synth.speak("one two three four", 1, slow.events);
  fast.synth.speak("one two three four", 2, fast.events);
  fast.clock.advance(600);
  slow.clock.advance(600);
  assert.equal(fast.ended(), 1);
  assert.equal(slow.ended(), 0);
});

test("pause holds the piece and resume lets it finish", () => {
  const { clock, synth, events, ended } = rig();
  const handle = synth.speak("one two three four", 1, events);

  clock.advance(100);
  handle.pause();
  clock.advance(10_000);
  assert.equal(ended(), 0);
  handle.resume();
  clock.advance(2_000);
  assert.equal(ended(), 1);
});

test("cancel never reports an end and leaves no timer behind", () => {
  const { clock, synth, events, ended } = rig();

  synth.speak("one two", 1, events).cancel();
  clock.advance(10_000);
  assert.equal(ended(), 0);
  assert.equal(clock.active(), 0);
});
