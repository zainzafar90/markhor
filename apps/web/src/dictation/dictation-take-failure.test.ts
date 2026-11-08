import assert from "node:assert/strict";
import { test } from "node:test";

import { ADDED_AT_END, MIC_MAY_BE_ON, NO_SPEECH } from "./dictation-notice.ts";
import { rig } from "./dictation-take-fixture.ts";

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

function settle(): Promise<void> {
  return new Promise((resolve) => setImmediate(resolve));
}

test("a cancel that could not close the mic says it may still be on until the real end", async () => {
  const { promise: closed, resolve: closeNow } = Promise.withResolvers<void>();
  const { controller, emit } = rig({
    handle: { cancel: () => Promise.resolve(false), closed },
  });

  controller.toggle();
  emit({ kind: "listening" });
  controller.cancel();
  await settle();

  assert.equal(controller.get().view.phase, "idle");
  assert.equal(controller.get().notice, MIC_MAY_BE_ON);
  assert.equal(MIC_MAY_BE_ON.text, "Microphone may still be on. Reload to stop it.");

  closeNow();
  await settle();

  assert.equal(controller.get().notice, null);
});

test("a cancel that closed the mic leaves no warning", async () => {
  const { controller, emit } = rig();

  controller.toggle();
  emit({ kind: "listening" });
  controller.cancel();
  await settle();

  assert.equal(controller.get().notice, null);
});
