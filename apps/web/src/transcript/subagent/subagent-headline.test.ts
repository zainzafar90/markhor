import assert from "node:assert/strict";
import test from "node:test";

import { subagentHeadline } from "./subagent-headline.ts";

const BASE = { status: "running", tool_uses: 2, total_tokens: 9, steps: ["Read", "Grep"] } as const;

test("the headline shows the state and the latest step only", () => {
  assert.equal(subagentHeadline(BASE), "Working · Grep");
  assert.equal(subagentHeadline({ ...BASE, status: "completed" }), "Done · Grep");
});

test("a sub-agent with no step yet shows just its state", () => {
  assert.equal(subagentHeadline({ ...BASE, steps: [] }), "Working");
});
