import assert from "node:assert/strict";
import { test } from "node:test";

import { countMatchesAbove } from "./find-above.ts";

test("viewport anchoring counts dense matches without measuring every range", () => {
  const text = "a ".repeat(100_000);
  let reads = 0;
  const bottom = (_start: number, end: number): number => {
    reads += 1;

    return end;
  };

  assert.equal(countMatchesAbove(text, /a/g, [{ start: 0, end: text.length }], 100, bottom), 50);
  assert.ok(reads < 30);
});

test("a phrase crossing layout blocks measures its complete rectangle", () => {
  const text = "a\nb";
  const segments = [
    { start: 0, end: 1 },
    { start: 2, end: 3 },
  ];

  assert.equal(
    countMatchesAbove(text, /a\s+b/g, segments, 20, (start, end) =>
      start === 0 && end === 3 ? 30 : 10,
    ),
    0,
  );
});
