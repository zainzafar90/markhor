import assert from "node:assert/strict";
import { test } from "node:test";

import { ADDED_AT_END, HINT, NO_SPEECH } from "./dictation-notice.ts";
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

test("an empty final after a partial still keeps the partial, so speech is never dropped", () => {
  const { controller, emit, delivered } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  emit({ kind: "partial", text: "keep this" });
  controller.stop();
  emit({ kind: "final", text: "" });

  assert.deepEqual(delivered, [{ text: "keep this", context: "draft-1" }]);
});

test("a stop that never gets a final result delivers the last partial after the grace time", () => {
  const { controller, emit, clock, delivered, calls } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  emit({ kind: "partial", text: "almost lost" });
  controller.stop();
  clock.advance(3000);

  assert.deepEqual(delivered, [{ text: "almost lost", context: "draft-1" }]);
  assert.ok(calls.includes("cancel"));
  assert.equal(controller.get().view.phase, "idle");
});

test("a failure after some speech keeps the speech and still shows the error", () => {
  const { controller, emit, delivered } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  emit({ kind: "partial", text: "half a thought" });
  emit({ kind: "failed", failure: { reason: "busy", message: "Microphone is busy" } });

  assert.equal(delivered[0]?.text, "half a thought");
  assert.equal(controller.get().notice?.text, "Microphone is busy");
});

test("a denied mic delivers nothing and offers System Settings", () => {
  const { controller, emit, delivered } = rig();

  controller.toggle();
  emit({ kind: "failed", failure: { reason: "denied", message: "x" } });

  assert.deepEqual(delivered, []);
  assert.equal(controller.get().notice?.action, "open-settings");
  assert.equal(controller.get().view.phase, "idle");
});

test("a note from the insert, like Added at the end, shows after delivery", () => {
  const { controller, emit } = rig({ notice: ADDED_AT_END });

  controller.toggle();
  emit({ kind: "listening" });
  controller.stop();
  emit({ kind: "final", text: "typed on meanwhile" });

  assert.deepEqual(controller.get().notice, ADDED_AT_END);
});

test("stopping with nothing said says No speech heard", () => {
  const { controller, emit } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  controller.stop();
  emit({ kind: "final", text: "" });

  assert.deepEqual(controller.get().notice, NO_SPEECH);
});

test("losing focus to the system permission prompt does not cancel the opening take", () => {
  const { controller, emit, calls } = rig();

  controller.press("key");
  controller.stop();

  assert.equal(controller.get().view.phase, "starting");
  assert.ok(!calls.includes("cancel"));

  emit({ kind: "listening" });

  assert.equal(controller.get().view.phase, "listening");
});

test("pressing with no recognizer does nothing", () => {
  const { controller, calls } = rig({ recognizer: false });

  controller.press("key");
  controller.toggle();

  assert.equal(controller.get().view.phase, "idle");
  assert.deepEqual(calls, []);
});

test("a second press while a take is open does not start another", () => {
  const { controller, emit, calls } = rig();

  controller.press("key");
  emit({ kind: "listening" });
  controller.press("key");

  assert.equal(calls.filter((call) => call.startsWith("start")).length, 1);
});

test("leaving the composer mid-take still stops and delivers the words", () => {
  const { controller, emit, delivered } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  emit({ kind: "partial", text: "typed elsewhere" });
  controller.dispose();
  emit({ kind: "final", text: "typed elsewhere" });

  assert.deepEqual(delivered, [{ text: "typed elsewhere", context: "draft-1" }]);
});
