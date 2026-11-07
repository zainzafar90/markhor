import assert from "node:assert/strict";
import { test } from "node:test";

import { decidedStatus, readApprovalRequested } from "./approval-contract.ts";

const ID = "01920000-0000-7000-8000-00000000d001";

test("approval requested accepts the flag present or missing", () => {
  const base = { approval_id: ID, tool_name: "Bash", summary: "ls" };

  assert.equal(readApprovalRequested(base, "d").can_allow_session, false);
  assert.equal(
    readApprovalRequested({ ...base, can_allow_session: true }, "d").can_allow_session,
    true,
  );
});

test("each decision maps to its resolved status", () => {
  assert.equal(decidedStatus("allow"), "allowed");
  assert.equal(decidedStatus("allow_session"), "allowed_session");
  assert.equal(decidedStatus("deny"), "denied");
});
