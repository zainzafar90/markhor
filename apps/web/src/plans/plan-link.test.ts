import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { approvalForPlan, isNewestPlan, planToolFor } from "./plan-link.ts";

type Tool = Extract<Block, { kind: "tool" }>;
type Approval = Extract<Block, { kind: "approval" }>;

const base = { command_id: null };

function tool(ordinal: number, run: string, name = "ExitPlanMode"): Tool {
  return {
    ...base,
    block_id: `tool:${run}:${ordinal}`,
    ordinal,
    run_id: run,
    kind: "tool",
    tool_id: `t${ordinal}`,
    name,
    input_preview: "{}",
    input_blob_id: null,
    is_error: null,
    output_preview: null,
    blob_id: null,
  };
}

function approval(ordinal: number, run: string, toolName = "ExitPlanMode"): Approval {
  return {
    ...base,
    block_id: `apr:${ordinal}`,
    ordinal,
    run_id: run,
    kind: "approval",
    approval_id: `a${ordinal}`,
    tool_name: toolName,
    summary: "",
    status: "pending",
    can_allow_session: false,
  };
}

test("an approval finds the plan call right before it in the same run", () => {
  const first = tool(1, "r1");
  const second = tool(4, "r1");
  const blocks = [first, tool(2, "r1", "Bash"), second, tool(5, "r2"), approval(6, "r1")];

  assert.equal(planToolFor(blocks, approval(6, "r1")), second);
  assert.equal(planToolFor([first], approval(6, "r2")), null);
});

test("a later Bash approval never links to the earlier plan", () => {
  const blocks = [tool(1, "r1"), approval(2, "r1"), approval(3, "r1", "Bash")];

  assert.equal(planToolFor(blocks, approval(3, "r1", "Bash")), null);
});

test("a plan call finds its own approval, not another tool's", () => {
  const plan = tool(2, "r1");
  const mine = approval(3, "r1");
  const blocks = [plan, approval(1, "r1"), approval(4, "r1", "Bash"), mine, approval(9, "r1")];

  assert.equal(approvalForPlan(blocks, plan), mine);
  assert.equal(approvalForPlan([plan], plan), null);
});

test("only the latest plan call counts as the newest", () => {
  const old = tool(1, "r1");
  const latest = tool(5, "r2");

  assert.equal(isNewestPlan([old, latest], old), false);
  assert.equal(isNewestPlan([old, latest], latest), true);
});
