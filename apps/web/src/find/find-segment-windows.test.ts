import assert from "node:assert/strict";
import { test } from "node:test";

import { segmentWindows } from "./find-segment-windows.ts";

test("find measures only visible blocks near the end of a large row", () => {
  const segments = Array.from({ length: 100_000 }, (_, at) => ({
    start: at * 10,
    end: at * 10 + 9,
  }));
  let reads = 0;
  const windows = segmentWindows(
    segments,
    (at) => {
      reads += 1;

      const top = Math.floor(at / 10) * 20;

      return { top, bottom: top + 19, left: 0, right: 10 };
    },
    { top: 1_999_900, bottom: 1_999_919, left: 0, right: 100 },
  );

  assert.deepEqual(windows, [{ start: 999_950, end: 999_959 }]);
  assert.ok(reads < 150, `measured ${reads} characters`);
});
