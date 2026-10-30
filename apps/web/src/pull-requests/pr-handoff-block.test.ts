import assert from "node:assert/strict";
import { test } from "node:test";

import { applyBlock, wrapBlock } from "./pr-handoff-block.ts";

const FIX = wrapBlock("fix-checks", "first");
const REVIEW = wrapBlock("address-review", "review");

test("an empty composer gets just the block", () => {
  assert.equal(applyBlock("", "fix-checks", FIX), FIX);
  assert.equal(applyBlock("  \n", "fix-checks", FIX), FIX);
});

test("text already in the composer stays above the hand-off", () => {
  assert.equal(applyBlock("please look\n", "fix-checks", FIX), `please look\n\n${FIX}`);
});

test("a second press replaces only its own earlier block", () => {
  const before = `mine\n\n${FIX}\n\nmore of mine`;
  const next = wrapBlock("fix-checks", "second");

  assert.equal(applyBlock(before, "fix-checks", next), `mine\n\n${next}\n\nmore of mine`);
});

test("another kind of hand-off is left alone", () => {
  const before = applyBlock(applyBlock("", "address-review", REVIEW), "fix-checks", FIX);
  const next = wrapBlock("fix-checks", "again");
  const after = applyBlock(before, "fix-checks", next);

  assert.ok(after.includes(REVIEW));
  assert.ok(after.includes(next));
  assert.ok(!after.includes(FIX));
});

test("a start marker without its end is not a block, so nothing is deleted", () => {
  const broken = "mine\n<!-- markhor-handoff:fix-checks -->\nhalf";
  const out = applyBlock(broken, "fix-checks", FIX);

  assert.ok(out.startsWith(broken));
  assert.ok(out.endsWith(FIX));
});

test("a quoted marker line inside a comment is not mistaken for a block edge", () => {
  const block = wrapBlock("fix-checks", "> <!-- /markhor-handoff:fix-checks -->\n> tail");
  const out = applyBlock(`top\n\n${block}`, "fix-checks", FIX);

  assert.equal(out, `top\n\n${FIX}`);
});
