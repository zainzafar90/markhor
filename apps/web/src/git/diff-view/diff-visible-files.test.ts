import assert from "node:assert/strict";
import { test } from "node:test";

import { visibleFiles } from "./diff-visible-files.ts";

const FILES = [{ path: "a.ts" }, { path: "a.test.ts" }, { path: "b.test.ts" }];

test("tests drop only when hiding, except the target", () => {
  assert.equal(visibleFiles(FILES, "show", undefined), FILES);
  assert.deepEqual(visibleFiles(FILES, "hide", undefined), [{ path: "a.ts" }]);
  assert.deepEqual(visibleFiles(FILES, "hide", "b.test.ts"), [
    { path: "a.ts" },
    { path: "b.test.ts" },
  ]);
});
