import assert from "node:assert/strict";
import { test } from "node:test";

import { readReviewTeams } from "./pull-request-team-contract.ts";

test("old servers send no teams and read as none", () => {
  assert.deepEqual(readReviewTeams(undefined, "h.review_teams"), []);
});

test("asked teams read with org slug and name", () => {
  assert.deepEqual(readReviewTeams([{ slug: "zain/core", name: "Core crew" }], "h.review_teams"), [
    { slug: "zain/core", name: "Core crew" },
  ]);
});

test("a malformed team is refused", () => {
  assert.throws(() => readReviewTeams([{ slug: 1, name: "x" }], "h.review_teams"));
  assert.throws(() => readReviewTeams("core", "h.review_teams"));
});
