import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { pendingAsk } from "./deck-ask.ts";

function approval(ordinal: number, status: "pending" | "allowed"): Block {
  return {
    block_id: `b${ordinal}`,
    ordinal,
    command_id: null,
    run_id: null,
    kind: "approval",
    approval_id: `a${ordinal}`,
    tool_name: "Bash",
    summary: `run ${ordinal}`,
    status,
    can_allow_session: false,
  };
}

test("the newest pending approval is the ask", () => {
  const ask = pendingAsk([approval(1, "pending"), approval(2, "pending"), approval(3, "allowed")]);

  assert.deepEqual(ask, { kind: "approval", approvalId: "a2", summary: "run 2" });
});

test("nothing pending means no ask", () => {
  assert.equal(pendingAsk([approval(1, "allowed")]), null);
  assert.equal(pendingAsk([]), null);
});
