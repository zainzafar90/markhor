import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../diff-patch.ts";
import { DIFF_SYNTAX_LIMIT_CHARS, syntaxSource } from "./diff-syntax.ts";

test("one text line per patch line, hunks blank", () => {
  const lines = patchLines("@@ -1 +1 @@\n-let a\n+let b\n");

  assert.deepEqual(syntaxSource("x.ts", lines), { text: "\nlet a\nlet b", language: "ts" });
});

test("no extension or too large stays plain", () => {
  assert.equal(syntaxSource("Makefile", patchLines("+a\n")), null);
  assert.equal(
    syntaxSource("a.ts", patchLines(`+${"x".repeat(DIFF_SYNTAX_LIMIT_CHARS + 1)}\n`)),
    null,
  );
});
