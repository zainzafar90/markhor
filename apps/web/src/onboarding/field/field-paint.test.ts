import assert from "node:assert/strict";
import { test } from "node:test";

import { alphaOf, parseRgb } from "./field-paint.ts";

test("a computed rgb colour reads back as its three channels", () => {
  assert.deepEqual(parseRgb("rgb(69, 194, 168)"), [69, 194, 168]);
  assert.deepEqual(parseRgb("rgba(69, 194, 168, 0.5)"), [69, 194, 168]);
});

test("a color(srgb) value scales to 0..255", () => {
  assert.deepEqual(parseRgb("color(srgb 1 0.5 0)"), [255, 128, 0]);
});

test("a colour it cannot read falls back to a quiet grey, never to black", () => {
  assert.deepEqual(parseRgb(""), [138, 143, 152]);
});

test("a stronger step is more opaque, and the whole field scales with its strength", () => {
  assert.ok(alphaOf(6, 1) > alphaOf(1, 1));
  assert.ok(alphaOf(3, 0.7) < alphaOf(3, 1));
});
