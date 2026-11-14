import assert from "node:assert/strict";
import { test } from "node:test";

import { isCardBlock, isShowFileBlock } from "./card-block.ts";

test("plan and show_file calls are cards; other tools and kinds are not", () => {
  assert.equal(isCardBlock({ kind: "tool", name: "ExitPlanMode" }), true);
  assert.equal(isCardBlock({ kind: "tool", name: "mcp__markhor__show_file" }), true);
  assert.equal(isCardBlock({ kind: "tool", name: "mcp__markhor__next_step" }), false);
  assert.equal(isCardBlock({ kind: "tool", name: "Bash" }), false);
  assert.equal(isCardBlock({ kind: "assistant_text" }), false);
  assert.equal(isCardBlock(undefined), false);
  assert.equal(isShowFileBlock({ kind: "tool", name: "ExitPlanMode" }), false);
});
