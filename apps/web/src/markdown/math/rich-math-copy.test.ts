import assert from "node:assert/strict";
import { test } from "node:test";

import { copiedTex, type CopyScope } from "./rich-math-copy.ts";

function scope(inside: boolean[]): CopyScope<string> {
  const [anchor = true, focus = true] = inside;
  const answers = new Map([
    ["anchor", anchor],
    ["focus", focus],
  ]);

  return { contains: (node) => answers.get(node ?? "") ?? false };
}

test("a selection wholly inside the formula copies its TeX, not rendered glyphs", () => {
  assert.equal(copiedTex(scope([true, true]), { anchor: "anchor", focus: "focus" }, "x^2"), "x^2");
});

test("a selection that runs past the formula keeps the browser's own copy", () => {
  assert.equal(copiedTex(scope([true, false]), { anchor: "anchor", focus: "focus" }, "x^2"), null);
  assert.equal(copiedTex(scope([false, true]), { anchor: "anchor", focus: "focus" }, "x^2"), null);
});

test("no selection keeps the browser's own copy", () => {
  assert.equal(copiedTex(scope([true, true]), null, "x^2"), null);
});
