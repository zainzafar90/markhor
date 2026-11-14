import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_PAGE_BYTES, isPageFile } from "./page-rule.ts";

test("html and htm files up to 5 MiB are pages", () => {
  assert.equal(isPageFile({ path: "out/toy.html", size: 10, kind: "file" }), true);
  assert.equal(isPageFile({ path: "out/TOY.HTM", size: MAX_PAGE_BYTES, kind: "file" }), true);
});

test("too large, other kinds and other names are not pages", () => {
  assert.equal(isPageFile({ path: "a.html", size: MAX_PAGE_BYTES + 1, kind: "file" }), false);
  assert.equal(isPageFile({ path: "a.html", size: 1, kind: "image" }), false);
  assert.equal(isPageFile({ path: "a.svg", size: 1, kind: "file" }), false);
  assert.equal(isPageFile({ path: "a.md", size: 1, kind: "file" }), false);
  assert.equal(isPageFile({ path: "html", size: 1, kind: "file" }), false);
});
