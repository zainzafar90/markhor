import assert from "node:assert/strict";
import { test } from "node:test";

import { diffTargetIndex } from "./diff-target.ts";

const FILES = [{ path: "src/a.ts" }, { path: "src/b.ts" }];

test("an absolute tool path finds its relative diff file", () => {
  assert.equal(diffTargetIndex(FILES, "/work/repo/src/b.ts"), 1);
  assert.equal(diffTargetIndex(FILES, "src/a.ts"), 0);
});

test("no target or an unknown path finds nothing", () => {
  assert.equal(diffTargetIndex(FILES, undefined), -1);
  assert.equal(diffTargetIndex(FILES, "/work/other/c.ts"), -1);
  assert.equal(diffTargetIndex(FILES, "/work/repo/xsrc/b.ts"), -1);
});
