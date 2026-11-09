import assert from "node:assert/strict";
import { test } from "node:test";

import {
  clampSize,
  fontStack,
  parseChatWidth,
  parseSize,
  parseSmoothing,
} from "./typography-values.ts";

test("sizes clamp to their range in half steps", () => {
  assert.equal(clampSize("ui", 3), 12);
  assert.equal(clampSize("ui", 99), 20);
  assert.equal(clampSize("code", 9.9), 10);
  assert.equal(clampSize("code", 13.3), 13.5);
});

test("unset, junk and default sizes read as unset", () => {
  assert.equal(parseSize("ui", null), null);
  assert.equal(parseSize("ui", ""), null);
  assert.equal(parseSize("ui", "big"), null);
  assert.equal(parseSize("ui", "-4"), null);
  assert.equal(parseSize("ui", "14"), null);
  assert.equal(parseSize("code", "12.5"), null);
});

test("a saved size reads back clamped", () => {
  assert.equal(parseSize("prompt", "16"), 16);
  assert.equal(parseSize("prompt", "400"), 20);
});

test("smoothing and width fall back to defaults", () => {
  assert.equal(parseSmoothing("auto"), "auto");
  assert.equal(parseSmoothing("none"), "antialiased");
  assert.equal(parseChatWidth("full"), "full");
  assert.equal(parseChatWidth(null), "comfortable");
  assert.equal(parseChatWidth("huge"), "comfortable");
});

test("family names are sanitised before CSS", () => {
  assert.equal(fontStack(null), null);
  assert.equal(fontStack("  "), null);
  assert.equal(fontStack("Inter"), '"Inter", ');
  assert.equal(fontStack('Evil"; } body { x: y, Inter'), '"Evil  body  x y", "Inter", ');
  assert.equal(fontStack("a,b,c,d,e"), '"a", "b", "c", "d", ');
});
