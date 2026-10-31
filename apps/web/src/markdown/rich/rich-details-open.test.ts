import assert from "node:assert/strict";
import { test } from "node:test";

import { openDetailsAround, type TreeNode } from "./rich-details-open.ts";

function node(tagName: string, parent: TreeNode | null): TreeNode & { open: boolean } {
  return { tagName, parentElement: parent, open: false };
}

test("find opens every closed details around the match, so a hit in a nested block is visible", () => {
  const outer = node("DETAILS", null);
  const inner = node("DETAILS", outer);
  const text = node("P", inner);

  assert.equal(openDetailsAround(text), true);
  assert.equal(outer.open, true);
  assert.equal(inner.open, true);
});

test("a match outside any details opens nothing and reports no change", () => {
  const text = node("P", node("DIV", null));

  assert.equal(openDetailsAround(text), false);
});

test("a details that is already open reports no change, so find does not re-scroll for nothing", () => {
  const details = node("DETAILS", null);
  const text = node("P", details);

  details.open = true;

  assert.equal(openDetailsAround(text), false);
});
