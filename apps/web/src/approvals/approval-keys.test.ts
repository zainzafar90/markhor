import assert from "node:assert/strict";
import { test } from "node:test";

import { approvalKeyAction } from "./approval-keys.ts";

const body = { tagName: "BODY" };
const OFFERED = { session: true };
const PLAIN = { session: false };

test("1, 2 and 3 answer allow, allow for session and deny", () => {
  assert.equal(approvalKeyAction("1", body, PLAIN), "allow");
  assert.equal(approvalKeyAction("2", body, OFFERED), "allow_session");
  assert.equal(approvalKeyAction("3", body, PLAIN), "deny");
});

test("2 does nothing when the request cannot be remembered", () => {
  assert.equal(approvalKeyAction("2", body, PLAIN), null);
});

test("other keys are ignored", () => {
  assert.equal(approvalKeyAction("4", body, OFFERED), null);
  assert.equal(approvalKeyAction("a", body, OFFERED), null);
  assert.equal(approvalKeyAction("1", null, OFFERED), "allow");
});

test("typing in a field never answers", () => {
  for (const target of [
    { tagName: "INPUT" },
    { tagName: "textarea" },
    { tagName: "DIV", isContentEditable: true },
  ]) {
    assert.equal(approvalKeyAction("1", target, OFFERED), null);
  }
});
