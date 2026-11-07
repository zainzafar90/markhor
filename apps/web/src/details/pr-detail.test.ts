import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrSummary } from "../contract/git/git-status-contract.ts";
import { prDetail } from "./pr-detail.ts";

function pr(patch: Partial<PrSummary>): PrSummary {
  return { number: 1, url: "u", state: "open", checks: null, head: null, ...patch };
}

test("checks and state read in a few words", () => {
  assert.deepEqual(prDetail(pr({ checks: "passing" })), { text: "passing", tone: "good" });
  assert.deepEqual(prDetail(pr({ checks: "failing" })), { text: "failing", tone: "bad" });
  assert.deepEqual(prDetail(pr({ checks: "pending" })), { text: "pending", tone: "wait" });
  assert.deepEqual(prDetail(pr({ state: "draft", checks: "passing" })), {
    text: "draft · passing",
    tone: "good",
  });
});

test("state shows alone, and unread or empty states show nothing extra", () => {
  assert.deepEqual(prDetail(pr({ state: "merged" })), { text: "merged", tone: "plain" });
  assert.deepEqual(prDetail(pr({ state: "closed", checks: "none" })), {
    text: "closed",
    tone: "plain",
  });
  assert.equal(prDetail(pr({ state: "open", checks: "none" })), null);
  assert.equal(prDetail(pr({ state: null, checks: null })), null);
});
