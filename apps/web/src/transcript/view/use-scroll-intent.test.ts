import assert from "node:assert/strict";
import { test } from "node:test";

import { keyIntent } from "./use-scroll-intent.ts";

test("Shift+Space pages up and stops following", () => {
  assert.equal(keyIntent(" ", true), "unstick");
});

test("Space alone pages down", () => {
  assert.equal(keyIntent(" ", false), null);
});

test("Tab focus scroll counts as input while held", () => {
  assert.equal(keyIntent("Tab", false), "hold");
  assert.equal(keyIntent("Tab", true), "hold");
});

test("up keys stop following", () => {
  assert.equal(keyIntent("PageUp", false), "unstick");
});
