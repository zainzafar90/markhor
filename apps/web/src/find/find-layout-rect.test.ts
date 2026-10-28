import assert from "node:assert/strict";
import { test } from "node:test";

import { layoutRect } from "./find-layout-rect.ts";
import { segmentWindows } from "./find-segment-windows.ts";

test("collapsed details do not hide a preceding visible find segment", () => {
  const boxes = [
    { top: 10, bottom: 30, left: 0, right: 10 },
    { top: 0, bottom: 0, left: 0, right: 0 },
    { top: 30, bottom: 50, left: 0, right: 10 },
  ];
  const closed = [{ top: 30, bottom: 35, left: 0, right: 10 }];
  const windows = segmentWindows(
    [
      { start: 0, end: 3 },
      { start: 4, end: 7 },
      { start: 8, end: 11 },
    ],
    (at) => layoutRect(boxes[Math.floor(at / 4)]!, closed),
    { top: 15, bottom: 25, left: 0, right: 100 },
  );

  assert.deepEqual(windows, [{ start: 0, end: 3 }]);
});

test("nested hidden details use the outer rendered summary anchor", () => {
  const empty = { top: 0, bottom: 0, left: 0, right: 0 };
  const outer = { top: 30, bottom: 50, left: 0, right: 100 };

  assert.deepEqual(layoutRect(empty, [empty, outer]), outer);
  assert.deepEqual(layoutRect(outer, [empty]), outer);
});
