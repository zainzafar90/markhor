import assert from "node:assert/strict";
import { test } from "node:test";

import type { ThemeRead } from "./rich-theme-read.ts";
import { steadyTheme } from "./rich-theme-read.ts";

function ok(signature: string): ThemeRead {
  return { kind: "ok", theme: { signature, dark: false, vars: {} } };
}

test("an unchanged palette keeps the previous theme object", () => {
  const before = ok("a");

  assert.equal(steadyTheme(before, ok("a")), before);
});

test("a changed palette is the new theme", () => {
  const after = ok("b");

  assert.equal(steadyTheme(ok("a"), after), after);
});

test("the first read and a flip to failed are taken as they come", () => {
  const first = ok("a");
  const failed: ThemeRead = { kind: "failed", reason: "no colour" };

  assert.equal(steadyTheme(null, first), first);
  assert.equal(steadyTheme(first, failed), failed);
});

test("the same failure keeps its object, a different one does not", () => {
  const before: ThemeRead = { kind: "failed", reason: "no colour" };
  const other: ThemeRead = { kind: "failed", reason: "incomplete" };

  assert.equal(steadyTheme(before, { kind: "failed", reason: "no colour" }), before);
  assert.equal(steadyTheme(before, other), other);
});
