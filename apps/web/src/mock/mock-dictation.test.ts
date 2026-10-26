import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeClock } from "../dictation/dictation-take-fixture.ts";
import type { RecognizerEvent } from "../dictation/dictation-recognizer.ts";
import { mockRecognizer } from "./mock-dictation.ts";

function run(words: readonly string[] = ["add", "a", "test", "now"]) {
  const clock = fakeClock();
  const seen: RecognizerEvent[] = [];
  const take = mockRecognizer({ words, later: clock.later, every: clock.every }).start(
    { language: null },
    (event) => seen.push(event),
  );

  return { clock, seen, take };
}

test("the fake mic opens, then speaks one more word each beat", () => {
  const { clock, seen } = run();

  clock.advance(2000);

  const partials = seen.flatMap((event) => (event.kind === "partial" ? [event.text] : []));

  assert.equal(seen[0]?.kind, "listening");
  assert.deepEqual(partials, ["add", "add a", "add a test", "add a test now"]);
});

test("stop ends with a final holding the words so far", () => {
  const { clock, seen, take } = run();

  clock.advance(700);
  take.stop();
  clock.advance(500);

  assert.deepEqual(seen.at(-1), { kind: "final", text: "add a" });
});

test("cancel stops all events and leaves no timer running", () => {
  const { clock, seen, take } = run();

  clock.advance(700);

  const before = seen.length;

  take.cancel();
  clock.advance(5000);

  assert.equal(seen.length, before);
  assert.equal(clock.active(), 0);
});

test("it reports levels as numbers between 0 and 1", () => {
  const { clock, seen } = run();

  clock.advance(1000);

  const levels = seen.flatMap((event) => (event.kind === "level" ? [event.level] : []));

  assert.ok(levels.length > 3);
  assert.ok(levels.every((level) => level >= 0 && level <= 1));
});
