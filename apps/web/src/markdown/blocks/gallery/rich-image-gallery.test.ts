import assert from "node:assert/strict";
import test from "node:test";

import { startIndex, stepIndex } from "./rich-image-gallery.ts";

test("stepIndex wraps forward and back", () => {
  assert.equal(stepIndex(2, 3, 1), 0);
  assert.equal(stepIndex(0, 3, -1), 2);
  assert.equal(stepIndex(1, 3, 1), 2);
  assert.equal(stepIndex(0, 0, 1), 0);
});

test("startIndex finds the opened image", () => {
  const images = [
    { src: "a", alt: "" },
    { src: "b", alt: "" },
  ];

  assert.equal(startIndex(images, "b"), 1);
  assert.equal(startIndex(images, "z"), -1);
});
