import assert from "node:assert/strict";
import { test } from "node:test";

import { MIC_MAY_BE_ON } from "./dictation-notice.ts";
import { rig } from "./dictation-take-fixture.ts";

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
