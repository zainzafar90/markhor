import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { createPlanOffWatch } from "./plan-off-watch.ts";

type Approval = Extract<Block, { kind: "approval" }>;

function approval(id: string, status: Approval["status"], toolName = "ExitPlanMode"): Approval {
  return {
    block_id: id,
    ordinal: 1,
    run_id: "r1",
    command_id: null,
    kind: "approval",
    approval_id: `a-${id}`,
    tool_name: toolName,
    summary: "",
    status,
    can_allow_session: false,
  };
}

function rig() {
  const blocks = new Map<string, Approval>();
  const calls = { off: 0 };
  const watch = createPlanOffWatch(
    {
      awaitingIds: () =>
        [...blocks.values()].filter((b) => b.status === "pending").map((b) => b.block_id),
      get: (id) => blocks.get(id),
    },
    () => {
      calls.off += 1;
    },
  );

  return { blocks, calls, watch };
}

test("a plan approval allowed after it was seen pending turns plan off, no card needed", () => {
  const { blocks, calls, watch } = rig();

  blocks.set("p", approval("p", "pending"));
  watch.check();
  blocks.set("p", approval("p", "allowed"));
  watch.check();

  assert.equal(calls.off, 1);
});

test("it fires once, however often the block is checked after", () => {
  const { blocks, calls, watch } = rig();

  blocks.set("p", approval("p", "pending"));
  watch.check();
  blocks.set("p", approval("p", "allowed"));
  watch.check();
  watch.check();

  assert.equal(calls.off, 1);
});

test("denied, expired or never seen pending leaves plan on", () => {
  const { blocks, calls, watch } = rig();

  blocks.set("d", approval("d", "pending"));
  blocks.set("e", approval("e", "pending"));
  watch.check();
  blocks.set("d", approval("d", "denied"));
  blocks.set("e", approval("e", "expired"));
  blocks.set("old", approval("old", "allowed"));
  watch.check();

  assert.equal(calls.off, 0);
});

test("another tool's approval never turns plan off", () => {
  const { blocks, calls, watch } = rig();

  blocks.set("b", approval("b", "pending", "Bash"));
  watch.check();
  blocks.set("b", approval("b", "allowed", "Bash"));
  watch.check();

  assert.equal(calls.off, 0);
});

test("an approval pending among others is still watched", () => {
  const { blocks, calls, watch } = rig();

  blocks.set("b", approval("b", "pending", "Bash"));
  blocks.set("p", approval("p", "pending"));
  watch.check();
  blocks.set("p", approval("p", "allowed"));
  watch.check();

  assert.equal(calls.off, 1);
});
