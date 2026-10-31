import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrCheck } from "../../contract/git/pull-request-checks-contract.ts";
import { checkSummaryLine, orderChecks, requiredText } from "./pr-checks-order.ts";

function check(name: string, state: PrCheck["state"]): PrCheck {
  return { name, state, required: null, duration_ms: null, details_url: null, rerunnable: false };
}

test("failing checks come first, then pending, then the rest in their own order", () => {
  const ordered = orderChecks([
    check("lint", "passing"),
    check("deploy", "pending"),
    check("skip", "skipped"),
    check("test", "failing"),
    check("build", "passing"),
  ]);

  assert.deepEqual(
    ordered.map((each) => each.name),
    ["test", "deploy", "lint", "skip", "build"],
  );
});

test("ordering leaves the caller's list alone", () => {
  const input = [check("a", "passing"), check("b", "failing")];

  orderChecks(input);
  assert.equal(input[0]?.name, "a");
});

test("required reads unknown when the host did not say", () => {
  assert.equal(requiredText(true), "required");
  assert.equal(requiredText(false), "not required");
  assert.equal(requiredText(null), "required: unknown");
});

test("the summary line counts only the states that exist", () => {
  const line = checkSummaryLine([
    check("a", "failing"),
    check("b", "passing"),
    check("c", "passing"),
  ]);

  assert.equal(line, "1 failing, 2 passing");
  assert.equal(checkSummaryLine([]), "No checks reported");
});
