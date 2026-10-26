import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrChecks } from "../contract/pull-request-checks-contract.ts";
import { checksPollMs, headMoved, sectionIsStale } from "./pr-poll.ts";

function checks(state: "pending" | "passing"): PrChecks {
  return {
    head_sha: "a".repeat(40),
    summary: state,
    checks: [
      { name: "t", state, required: null, duration_ms: null, details_url: null, rerunnable: false },
    ],
    cut: { shown: 1, total: 1 },
  };
}

test("checks poll every 30 s while one is pending and every 2 min otherwise", () => {
  assert.equal(checksPollMs(checks("pending")), 30_000);
  assert.equal(checksPollMs(checks("passing")), 120_000);
  assert.equal(checksPollMs(undefined), 120_000);
});

test("a head that differs from the bound one has moved", () => {
  assert.equal(headMoved("a".repeat(40), "b".repeat(40)), true);
  assert.equal(headMoved("a".repeat(40), "a".repeat(40)), false);
});

test("nothing has moved while the bound head is not known yet", () => {
  assert.equal(headMoved(null, "b".repeat(40)), false);
});

test("a section read at another head is stale and never shown with this one", () => {
  assert.equal(sectionIsStale("a".repeat(40), "b".repeat(40)), true);
  assert.equal(sectionIsStale("a".repeat(40), "a".repeat(40)), false);
});
