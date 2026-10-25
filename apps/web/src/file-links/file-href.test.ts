import assert from "node:assert/strict";
import { test } from "node:test";

import { hrefPath } from "./file-href.ts";

test("a file: link and a relative link both give the path with its position", () => {
  assert.equal(hrefPath("file:///Users/me/app/src/a.ts:12"), "/Users/me/app/src/a.ts:12");
  assert.equal(hrefPath("src/a.ts#L3-L9"), "src/a.ts#L3-L9");
});

test("percent escapes are decoded so names with spaces resolve", () => {
  assert.equal(hrefPath("docs/a%20b.md#L3"), "docs/a b.md#L3");
});

test("a malformed escape gives no path instead of throwing", () => {
  assert.equal(hrefPath("src/%E0%A4%A.ts"), null);
});
