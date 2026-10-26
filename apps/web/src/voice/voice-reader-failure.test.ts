import assert from "node:assert/strict";
import { test } from "node:test";

import { createReader } from "./voice-reader.ts";
import { fakeSynth, last, OWNER, pieces, setup } from "./voice-reader-fixture.ts";
import type { ReadOwner } from "./voice-reader-types.ts";
import type { Synthesizer } from "./voice-synth-types.ts";

test("a voice error ends the reading and keeps the reason for the screen", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces);
  last(spoken).events.onError({ message: "The voice stopped" });
  assert.deepEqual(reader.state(), { kind: "failed", owner: OWNER, message: "The voice stopped" });
});

test("a failed reading clears when the next one starts", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, pieces);
  last(spoken).events.onError({ message: "x" });
  reader.start(OWNER, pieces);
  assert.equal(reader.state().kind, "reading");
});

test("no on-device voice refuses to start and says why instead of staying silent", () => {
  const fake = fakeSynth({ kind: "none", message: "No on-device voice here" });
  const reader = createReader({ synth: () => fake.synth, rate: () => 1 });

  reader.start(OWNER, pieces);
  assert.equal(fake.spoken.length, 0);
  assert.deepEqual(reader.state(), {
    kind: "failed",
    owner: OWNER,
    message: "No on-device voice here",
  });
});

test("a voice that cannot start the piece fails the reading with its own message", () => {
  const throwing: Synthesizer = {
    kind: "mock",
    availability: () => ({ kind: "ready" }),
    subscribe: () => () => {},
    speak() {
      throw new Error("No on-device voice here");
    },
  };
  const reader = createReader({ synth: () => throwing, rate: () => 1 });

  reader.start(OWNER, pieces);
  assert.deepEqual(reader.state(), {
    kind: "failed",
    owner: OWNER,
    message: "No on-device voice here",
  });
});

test("a device with no synthesizer at all refuses with a plain message", () => {
  const reader = createReader({ synth: () => null, rate: () => 1 });

  reader.start(OWNER, pieces);
  assert.deepEqual(reader.state(), {
    kind: "failed",
    owner: OWNER,
    message: "Reading aloud is not available here",
  });
});

test("an empty reply is refused with a message, not read as silence", () => {
  const { reader, spoken } = setup();

  reader.start(OWNER, []);
  assert.equal(spoken.length, 0);
  assert.deepEqual(reader.state(), {
    kind: "failed",
    owner: OWNER,
    message: "There is nothing to read in this reply",
  });
});

test("a failure before reading starts replaces a reading in progress and shows its reason", () => {
  const { reader, spoken } = setup();
  const other: ReadOwner = { conversationId: "c1", runId: "r2" };

  reader.start(OWNER, pieces);
  reader.fail(other, "Could not prepare this reply for reading");
  assert.equal(spoken[0]?.cancelled, true);
  assert.deepEqual(reader.state(), {
    kind: "failed",
    owner: other,
    message: "Could not prepare this reply for reading",
  });
});

test("a failed microphone close blocks only that reading attempt", async () => {
  const { reader, spoken } = setup();

  reader.waitFor(Promise.resolve(false));
  reader.start(OWNER, pieces);
  await Promise.resolve();
  assert.equal(spoken.length, 0);
  assert.equal(reader.state().kind, "failed");
  reader.start(OWNER, pieces);
  assert.equal(spoken.length, 1);
});

test("a newer pending microphone close also blocks already waiting playback", async () => {
  const { reader, spoken } = setup();
  const first = Promise.withResolvers<boolean>();
  const second = Promise.withResolvers<boolean>();

  reader.waitFor(first.promise);
  reader.start(OWNER, pieces);
  reader.waitFor(second.promise);
  first.resolve(true);
  await Promise.resolve();
  assert.equal(spoken.length, 0);
  second.resolve(true);
  await Promise.resolve();
  await Promise.resolve();
  await Promise.resolve();
  assert.equal(spoken.length, 1);
});

test("replacing a reading still reports the shared microphone close failure", async () => {
  const { reader, spoken } = setup();
  const closing = Promise.withResolvers<boolean>();

  reader.waitFor(closing.promise);
  reader.start(OWNER, pieces);
  reader.start(OWNER, pieces);
  closing.resolve(false);
  await Promise.resolve();

  assert.equal(spoken.length, 0);
  assert.equal(reader.state().kind, "failed");
});
