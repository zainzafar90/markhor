import assert from "node:assert/strict";
import { test } from "node:test";

import { projectPath, queryString } from "./http-call.ts";

test("a project route escapes the id", () => {
  assert.equal(projectPath("a/b", "prs/7"), "/v1/projects/a%2Fb/prs/7");
});

test("a query string keeps set entries in order and drops null ones", () => {
  assert.equal(queryString({ harness: "claude", cursor: null, q: "a b" }), "?harness=claude&q=a+b");
  assert.equal(queryString({ cursor: null }), "");
});
