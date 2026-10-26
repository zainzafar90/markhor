import assert from "node:assert/strict";
import { test } from "node:test";

import { last, OWNER, pieces, reading, setup } from "./voice-reader-fixture.ts";
import type { ReadOwner } from "./voice-reader-types.ts";

test("starting reads the first piece at the saved speed and shows where it is", () => {
  const { reader, spoken } = setup(1.5);

  reader.start(OWNER, pieces);

  assert.equal(spoken.length, 1);
  assert.equal(last(spoken).text, "one");
  assert.equal(last(spoken).rate, 1.5);
  assert.deepEqual(reader.state(), {
    kind: "reading",
    phase: "speaking",
    owner: OWNER,
    index: 0,
    total: 3,
    segment: pieces[0],
  });
});

test("when a piece ends the next one is spoken, and the last end returns to idle", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces);
  last(spoken).events.onEnd();
  assert.equal(last(spoken).text, "two");
  last(spoken).events.onEnd();
  assert.equal(last(spoken).text, "three");
  last(spoken).events.onEnd();
  assert.deepEqual(reader.state(), { kind: "idle" });
});

test("pause and resume hold the same piece without starting a new one", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces);
  reader.pause();
  assert.equal(last(spoken).paused, true);
  assert.equal(reading(reader).phase, "paused");
  reader.resume();
  assert.equal(last(spoken).paused, false);
  assert.equal(spoken.length, 1);
});

test("next paragraph cancels the current piece and speaks the following one", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces);
  reader.next();
  assert.equal(spoken[0]?.cancelled, true);
  assert.equal(last(spoken).text, "two");
});

test("next paragraph on the last piece stops the reading", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces.slice(0, 1));
  reader.next();
  assert.equal(spoken[0]?.cancelled, true);
  assert.deepEqual(reader.state(), { kind: "idle" });
});

test("stop cancels the voice and goes idle", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces);
  reader.stop();
  assert.equal(last(spoken).cancelled, true);
  assert.deepEqual(reader.state(), { kind: "idle" });
});

test("a second read replaces the first, so only one is ever speaking", () => {
  const { reader, spoken } = setup();
  const other: ReadOwner = { conversationId: "c1", runId: "r2" };

  reader.start(OWNER, pieces);
  reader.start(other, [{ blockId: "b2", blockIndex: 0, text: "later" }]);

  assert.equal(spoken[0]?.cancelled, true);
  assert.equal(last(spoken).text, "later");
  assert.equal(reading(reader).owner.runId, "r2");
});

test("an end reported by a cancelled piece does not advance the new reading", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces);

  const first = last(spoken);

  reader.start(OWNER, pieces);
  first.events.onEnd();
  assert.equal(spoken.length, 2);
  assert.equal(reading(reader).index, 0);
});

test("a speed change speaks the current piece again at the new speed", () => {
  const { reader, spoken, setSpeed } = setup(1);

  reader.start(OWNER, pieces);
  setSpeed(2);
  reader.restartAtNewSpeed();
  assert.equal(spoken[0]?.cancelled, true);
  assert.equal(last(spoken).text, "one");
  assert.equal(last(spoken).rate, 2);
});

test("a speed change while paused waits for resume and then speaks at the new speed", () => {
  const { reader, spoken, setSpeed } = setup(1);

  reader.start(OWNER, pieces);
  reader.pause();
  setSpeed(1.25);
  reader.restartAtNewSpeed();
  assert.equal(spoken.length, 1);
  reader.resume();
  assert.equal(spoken.length, 2);
  assert.equal(last(spoken).rate, 1.25);
  assert.equal(reading(reader).phase, "speaking");
});

test("listeners hear every change and stop hearing after they unsubscribe", () => {
  const { reader, spoken } = setup();
  let heard = 0;
  const off = reader.subscribe(() => (heard += 1));

  reader.start(OWNER, pieces);
  last(spoken).events.onEnd();
  assert.equal(heard, 2);
  off();
  reader.stop();
  assert.equal(heard, 2);
});
