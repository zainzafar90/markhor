import assert from "node:assert/strict";
import { test } from "node:test";

import { transcriptHeightChanged } from "./transcript-resize.ts";

test("width-only resize does not request another transcript scroll", () => {
  const heights = new WeakMap<object, number>();
  const target = {};
  const entry = { target, contentRect: { height: 600 } };

  assert.equal(transcriptHeightChanged(heights, [entry]), true);
  assert.equal(transcriptHeightChanged(heights, [entry]), false);
});

test("content and viewport height changes each request a transcript scroll", () => {
  const heights = new WeakMap<object, number>();
  const content = {};
  const viewport = {};
  const entries = [
    { target: content, contentRect: { height: 1000 } },
    { target: viewport, contentRect: { height: 600 } },
  ];

  assert.equal(transcriptHeightChanged(heights, entries), true);
  assert.equal(transcriptHeightChanged(heights, []), false);
  assert.equal(
    transcriptHeightChanged(heights, [{ target: content, contentRect: { height: 1100 } }]),
    true,
  );
  assert.equal(
    transcriptHeightChanged(heights, [{ target: viewport, contentRect: { height: 500 } }]),
    true,
  );
  assert.equal(transcriptHeightChanged(heights, entries), true);
  assert.equal(transcriptHeightChanged(heights, entries), false);
});
