import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_COLS, MAX_ROWS } from "../contract/workspace/terminal-contract.ts";
import {
  clampFont,
  DEFAULT_FONT,
  fitSize,
  loadFont,
  MAX_FONT,
  MIN_FONT,
  pinchFont,
  saveFont,
} from "./terminal-size.ts";

function memory(initial: string | null) {
  const stored = new Map<string, string>();

  if (initial !== null) {
    stored.set("markhor.terminal.font", initial);
  }

  return {
    getItem: (key: string) => stored.get(key) ?? null,
    setItem: (key: string, value: string) => void stored.set(key, value),
    removeItem: (key: string) => void stored.delete(key),
  };
}

test("fit counts whole cells and never goes below a usable size", () => {
  assert.deepEqual(fitSize({ width: 805, height: 490, cellWidth: 8, cellHeight: 20 }), {
    cols: 100,
    rows: 24,
  });
  assert.deepEqual(fitSize({ width: 5, height: 5, cellWidth: 8, cellHeight: 20 }), {
    cols: 2,
    rows: 1,
  });
});

test("fit stays inside the server limits", () => {
  const huge = fitSize({ width: 100_000, height: 100_000, cellWidth: 1, cellHeight: 1 });

  assert.deepEqual(huge, { cols: MAX_COLS, rows: MAX_ROWS });
});

test("fit with no measured cell gives no size instead of a guess", () => {
  assert.equal(fitSize({ width: 800, height: 400, cellWidth: 0, cellHeight: 0 }), null);
});

test("font size is clamped", () => {
  assert.equal(clampFont(1), MIN_FONT);
  assert.equal(clampFont(99), MAX_FONT);
  assert.equal(clampFont(13.4), 13);
});

test("a pinch scales the font by the finger distance", () => {
  assert.equal(pinchFont(12, 100, 150), 18);
  assert.equal(pinchFont(12, 100, 10), MIN_FONT);
});

test("a saved font comes back and junk falls back to the default", () => {
  const storage = memory(null);

  saveFont(storage, 17);
  assert.equal(loadFont(storage), 17);
  assert.equal(loadFont(memory("banana")), DEFAULT_FONT);
  assert.equal(loadFont(memory("500")), MAX_FONT);
  assert.equal(loadFont(null), DEFAULT_FONT);
});

test("a hidden pane measures zero and keeps the shell's size", () => {
  assert.equal(fitSize({ width: 0, height: 0, cellWidth: 8, cellHeight: 16 }), null);
});
