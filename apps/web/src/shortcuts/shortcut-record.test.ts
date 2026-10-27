import assert from "node:assert/strict";
import { test } from "node:test";

import { isRecordingTarget, readRecordedKey } from "./shortcut-record.ts";
import type { KeyEventLike } from "./shortcut-combo.ts";

function key(init: Partial<KeyEventLike> & { key: string; code: string }): KeyEventLike {
  return { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...init };
}

test("Escape cancels and keeps the old binding", () => {
  assert.deepEqual(readRecordedKey(key({ key: "Escape", code: "Escape" })), { kind: "cancel" });
});

test("Backspace or Delete alone clears to Unassigned", () => {
  assert.deepEqual(readRecordedKey(key({ key: "Backspace", code: "Backspace" })), {
    kind: "clear",
  });
  assert.deepEqual(readRecordedKey(key({ key: "Delete", code: "Delete" })), { kind: "clear" });
});

test("Tab moves focus and is never recorded, so a keyboard user is not trapped", () => {
  assert.deepEqual(readRecordedKey(key({ key: "Tab", code: "Tab" })), { kind: "passthrough" });
  assert.deepEqual(readRecordedKey(key({ key: "Tab", code: "Tab", shiftKey: true })), {
    kind: "passthrough",
  });
});

test("Control Tab is a real combo and is recorded", () => {
  const result = readRecordedKey(key({ key: "Tab", code: "Tab", ctrlKey: true }));

  assert.equal(result.kind, "combo");
});

test("a bare modifier keeps listening for the key that follows", () => {
  assert.deepEqual(readRecordedKey(key({ key: "Meta", code: "MetaLeft", metaKey: true })), {
    kind: "keep-listening",
  });
});

test("a modified key is taken as the combo", () => {
  const result = readRecordedKey(key({ key: "d", code: "KeyD", metaKey: true, shiftKey: true }));

  assert.deepEqual(result, {
    kind: "combo",
    combo: { meta: true, shift: true, ctrl: false, alt: false, key: "D" },
  });
});

test("Command Backspace is a combo, not a clear", () => {
  assert.equal(
    readRecordedKey(key({ key: "Backspace", code: "Backspace", metaKey: true })).kind,
    "combo",
  );
});

test("a key aimed at a chip that is recording is not for any shortcut", () => {
  class FakeElement extends EventTarget {
    recording: boolean;

    constructor(recording: boolean) {
      super();
      this.recording = recording;
    }

    closest(selector: string): FakeElement | null {
      return selector === '.shortcut-chip[aria-pressed="true"]' && this.recording ? this : null;
    }
  }

  Object.assign(globalThis, { Element: FakeElement });

  assert.equal(isRecordingTarget(new FakeElement(true)), true);
  assert.equal(isRecordingTarget(new FakeElement(false)), false);
  assert.equal(isRecordingTarget(null), false);
});
