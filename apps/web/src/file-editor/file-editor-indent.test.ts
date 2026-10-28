import assert from "node:assert/strict";
import { test } from "node:test";

import { indentEdit } from "./file-editor-indent.ts";

test("Tab inserts indentation at the caret", () => {
  assert.deepEqual(indentEdit("const x", 0, 0), { start: 0, end: 0, insert: "  " });
});

test("Tab indents every selected line without consuming the next line", () => {
  assert.deepEqual(indentEdit("one\ntwo\nthree", 1, 8), {
    start: 0,
    end: 7,
    insert: "  one\n  two",
  });
});
