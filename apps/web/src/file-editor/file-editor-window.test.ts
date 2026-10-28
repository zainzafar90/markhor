import assert from "node:assert/strict";
import { test } from "node:test";

import { visibleEditorRows } from "./file-editor-window.ts";

test("the large editor colours only rows intersecting its viewport", () => {
  const text = "abcdefghij".repeat(100_000);
  let reads = 0;
  const rows = visibleEditorRows(
    text,
    (at) => {
      reads += 1;

      return {
        top: Math.floor(at / 10) * 20,
        bottom: Math.floor(at / 10) * 20 + 20,
        left: (at % 10) * 10,
        right: (at % 10) * 10 + 10,
      };
    },
    { top: 1000, bottom: 1040, left: 0, right: 100 },
  );

  assert.deepEqual(
    rows.map(({ start, end }) => [start, end]),
    [
      [500, 510],
      [510, 520],
    ],
  );
  assert.ok(reads < 200, `${reads} rectangle reads`);
});

test("horizontal scrolling clips a giant unwrapped line", () => {
  const rows = visibleEditorRows(
    "x".repeat(1_000_000),
    (at) => ({ top: 0, bottom: 20, left: at * 10, right: at * 10 + 10 }),
    { top: 0, bottom: 20, left: 5000, right: 5100 },
  );

  assert.deepEqual(
    rows.map(({ start, end }) => [start, end]),
    [[500, 510]],
  );
});

test("wrapped visual rows retain the logical file line number", () => {
  const rows = visibleEditorRows(
    "abcdef\nnext",
    (at) => ({
      top: Math.floor(at / 3) * 20,
      bottom: Math.floor(at / 3) * 20 + 20,
      left: (at % 3) * 10,
      right: (at % 3) * 10 + 10,
    }),
    { top: 20, bottom: 80, left: 0, right: 100 },
  );

  assert.deepEqual(
    rows.map((row) => row.line),
    [1, 1, 2],
  );
});
