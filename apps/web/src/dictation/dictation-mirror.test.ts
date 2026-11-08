import assert from "node:assert/strict";
import { test } from "node:test";

import { mirrorParts } from "./dictation-mirror.ts";

const anchor = { draft: "fix the bug", start: 7, end: 7 };

test("the partial sits at the caret with the spaces the insert will add", () => {
  assert.deepEqual(mirrorParts(anchor, "fix the bug", "quickly now"), {
    before: "fix the ",
    ghost: "quickly now",
    after: " bug",
  });
});

test("a selection is replaced, as the insert will", () => {
  const selected = { draft: "fix the bug", start: 8, end: 11 };

  assert.deepEqual(mirrorParts(selected, "fix the bug", "issue"), {
    before: "fix the ",
    ghost: "issue",
    after: "",
  });
});

test("typing since the take began moves the partial to the end", () => {
  assert.deepEqual(mirrorParts(anchor, "fix the bug now", "please"), {
    before: "fix the bug now ",
    ghost: "please",
    after: "",
  });
});

test("nothing heard or no take means no mirror", () => {
  assert.equal(mirrorParts(anchor, "fix the bug", "  "), null);
  assert.equal(mirrorParts(null, "fix the bug", "words"), null);
});
