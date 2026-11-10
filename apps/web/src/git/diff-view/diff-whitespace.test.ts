import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../diff-patch.ts";
import { splitRows } from "./diff-split.ts";
import { carriedBy, ignoreWhitespace } from "./diff-whitespace.ts";

const PATCH = ["@@ -1,3 +1,3 @@", " a", "-  b", "-c", "+b", "+d", " e", ""].join("\n");

test("indent-only pairs fold into context; real changes stay", () => {
  const lines = patchLines(PATCH);
  const view = ignoreWhitespace(lines);

  assert.equal(view.lines.length, lines.length);
  assert.deepEqual([...view.hidden], [4]);
  assert.deepEqual(view.lines[2], { kind: "context", text: "b", oldNo: 2, newNo: 2 });
  assert.equal(view.lines[3]?.kind, "del");
  assert.equal(view.lines[5]?.kind, "add");
});

test("a patch with no whitespace-only pairs is unchanged", () => {
  const lines = patchLines("@@ -1 +1 @@\n-a\n+b\n");

  assert.deepEqual(ignoreWhitespace(lines), { lines, hidden: new Set() });
});

test("a hidden row's notes move to the context row that replaced it", () => {
  const lines = patchLines(PATCH);
  const view = ignoreWhitespace(lines);

  assert.deepEqual([...carriedBy(lines, view.hidden)], [[2, [4]]]);
});

function oldOrder(patch: string): number[] {
  const lines = patchLines(patch);
  const view = ignoreWhitespace(lines);

  return splitRows(view.lines, view.hidden).flatMap((row) => {
    const old = row.kind === "full" ? row.index : row.left;
    const no = old === null ? undefined : view.lines[old]?.oldNo;

    return no === undefined || no === null ? [] : [no];
  });
}

test("old-side line order stays ascending whichever pair collapses", () => {
  for (const patch of [PATCH, "@@ -1,2 +1,2 @@\n-a\n-  b\n+a\n+c\n"]) {
    const nos = oldOrder(patch);

    assert.deepEqual(
      nos,
      nos.toSorted((x, y) => x - y),
    );
  }
});
