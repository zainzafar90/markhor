import assert from "node:assert/strict";
import { test } from "node:test";

import { appendAll } from "./find-append.ts";

test("a row with hundreds of thousands of matches appends without overflowing", () => {
  const items = Array.from({ length: 400_000 }, (_, at) => at);
  const into: number[] = [];

  assert.throws(() => into.push(...items), RangeError, "the spread form overflows");
  appendAll(into, items);

  assert.equal(into.length, items.length);
});
