import assert from "node:assert/strict";
import { test } from "node:test";

import { keysSeen, markKeysSeen } from "./onboarding-keys-seen.ts";

test("a record that never saw the keys card has not seen it", () => {
  assert.equal(keysSeen({ kind: "none" }), false);
  assert.equal(keysSeen({ kind: "unreadable" }), false);
  assert.equal(keysSeen({ kind: "running", step: "done" }), false);
  assert.equal(keysSeen({ kind: "done" }), false);
});

test("marking a run or a done record sets the flag and keeps the rest", () => {
  assert.deepEqual(markKeysSeen({ kind: "running", step: "done", rerun: true }), {
    kind: "running",
    step: "done",
    rerun: true,
    keysSeen: true,
  });
  assert.deepEqual(markKeysSeen({ kind: "done" }), { kind: "done", keysSeen: true });
});

test("a device with no readable record has nothing to mark", () => {
  assert.equal(markKeysSeen({ kind: "none" }), null);
  assert.equal(markKeysSeen({ kind: "unreadable" }), null);
});

test("a marked record reads as seen", () => {
  const marked = markKeysSeen({ kind: "done" });

  assert.ok(marked !== null && keysSeen(marked));
});
