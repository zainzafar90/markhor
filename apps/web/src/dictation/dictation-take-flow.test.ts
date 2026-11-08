import assert from "node:assert/strict";
import { test } from "node:test";

import { HINT } from "./dictation-notice.ts";
import { rig } from "./dictation-take-fixture.ts";

test("pressing the key opens the mic in the system language and shows Listening", () => {
  const { controller, emit, calls } = rig();

  controller.press("key");
  assert.equal(controller.get().view.phase, "starting");

  emit({ kind: "listening" });

  assert.equal(controller.get().view.phase, "listening");
  assert.deepEqual(calls, ["start:en-GB"]);
});

test("a held key then release delivers the final text once", () => {
  const { controller, emit, clock, delivered, calls } = rig();

  controller.press("key");
  emit({ kind: "listening" });
  clock.advance(2000);
  emit({ kind: "partial", text: "hello" });
  controller.release("key");

  assert.equal(controller.get().view.phase, "finishing");
  assert.ok(calls.includes("stop"));

  emit({ kind: "final", text: "hello world" });

  assert.deepEqual(delivered, [{ text: "hello world", context: "draft-1" }]);
  assert.equal(controller.get().view.phase, "idle");
});

test("the words that landed stay in state for a screen reader to announce", () => {
  const { controller, emit } = rig();

  controller.press("key");
  emit({ kind: "listening" });
  emit({ kind: "final", text: "hello world" });

  assert.equal(controller.get().inserted, "hello world");

  controller.press("key");

  assert.equal(controller.get().inserted, null);
});

test("a key tapped under 300 ms cancels and teaches hold-to-talk", () => {
  const { controller, emit, clock, delivered, calls } = rig();

  controller.press("key");
  emit({ kind: "listening" });
  clock.advance(100);
  controller.release("key");

  assert.deepEqual(controller.get().notice, HINT);
  assert.ok(calls.includes("cancel"));
  assert.deepEqual(delivered, []);
  assert.equal(controller.get().view.phase, "idle");
});

test("a mic button tapped quickly keeps listening, and the next tap stops it", () => {
  const { controller, emit, clock, delivered } = rig();

  controller.press("pointer");
  emit({ kind: "listening" });
  clock.advance(80);
  controller.release("pointer");

  const view = controller.get().view;

  assert.equal(view.phase === "listening" && view.mode, "toggle");

  emit({ kind: "partial", text: "tap tap" });
  controller.press("pointer");
  emit({ kind: "final", text: "tap tap" });

  assert.equal(delivered.length, 1);
});

test("a mic button held then released stops like push to talk", () => {
  const { controller, emit, clock, calls } = rig();

  controller.press("pointer");
  emit({ kind: "listening" });
  clock.advance(1500);
  controller.release("pointer");

  assert.ok(calls.includes("stop"));
});

test("Escape discards the take: nothing is inserted and late results are ignored", () => {
  const { controller, emit, delivered, calls } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  emit({ kind: "partial", text: "never mind" });
  controller.cancel();
  emit({ kind: "final", text: "never mind" });

  assert.ok(calls.includes("cancel"));
  assert.deepEqual(delivered, []);
  assert.equal(controller.get().view.phase, "idle");
});
