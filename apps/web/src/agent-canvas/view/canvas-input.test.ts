import assert from "node:assert/strict";
import { test } from "node:test";

import { KEY_PAN, keyIntent, wheelIntent } from "./canvas-input.ts";

const plain = { deltaX: 0, deltaY: 0, deltaMode: 0, ctrlKey: false, metaKey: false };

test("a plain wheel or two-finger scroll pans against the delta", () => {
  assert.deepEqual(wheelIntent({ ...plain, deltaX: 10, deltaY: 30 }), {
    kind: "pan",
    dx: -10,
    dy: -30,
  });
});

test("line-mode wheels count 16 pixels a line", () => {
  assert.deepEqual(wheelIntent({ ...plain, deltaY: 3, deltaMode: 1 }), {
    kind: "pan",
    dx: -0,
    dy: -48,
  });
});

test("ctrl or cmd with the wheel zooms: up in, down out", () => {
  const up = wheelIntent({ ...plain, deltaY: -10, ctrlKey: true });
  const down = wheelIntent({ ...plain, deltaY: 10, metaKey: true });

  assert.equal(up.kind, "zoom");
  assert.ok(up.kind === "zoom" && up.factor > 1);
  assert.ok(down.kind === "zoom" && down.factor < 1);
});

test("one huge wheel notch cannot zoom more than a bounded step", () => {
  const huge = wheelIntent({ ...plain, deltaY: -5000, ctrlKey: true });

  assert.ok(huge.kind === "zoom" && huge.factor < 1.6);
});

test("keys: arrows pan, plus and minus zoom, zero fits", () => {
  assert.deepEqual(keyIntent("ArrowRight"), { kind: "pan", dx: -KEY_PAN, dy: 0 });
  assert.deepEqual(keyIntent("ArrowUp"), { kind: "pan", dx: 0, dy: KEY_PAN });
  assert.deepEqual(keyIntent("+"), { kind: "step", direction: 1 });
  assert.deepEqual(keyIntent("="), { kind: "step", direction: 1 });
  assert.deepEqual(keyIntent("-"), { kind: "step", direction: -1 });
  assert.deepEqual(keyIntent("0"), { kind: "fit" });
  assert.equal(keyIntent("a"), null);
});
