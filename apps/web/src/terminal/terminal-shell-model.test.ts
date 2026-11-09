import assert from "node:assert/strict";
import { test } from "node:test";

import { folderName, presenceLabel, shellLabel } from "./terminal-shell-model.ts";

test("shell labels count from one and mark ended shells", () => {
  assert.equal(shellLabel(0, false), "Shell 1");
  assert.equal(shellLabel(1, true), "Shell 2 (ended)");
});

test("the folder name is the last path segment", () => {
  assert.equal(folderName("/Users/zain/projects/markhor/"), "markhor");
  assert.equal(folderName("C:\\code\\app"), "app");
  assert.equal(folderName(""), null);
  assert.equal(folderName(undefined), null);
});

test("presence shows once someone besides you watches", () => {
  assert.equal(presenceLabel(0), null);
  assert.equal(presenceLabel(1), null);
  assert.equal(presenceLabel(2), "2 watching");
});
