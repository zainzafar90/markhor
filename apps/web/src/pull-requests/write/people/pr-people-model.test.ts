import assert from "node:assert/strict";
import { test } from "node:test";

import {
  labelProblem,
  labelWrite,
  loginProblem,
  reviewerWrite,
  suggestions,
} from "./pr-people-model.ts";

test("a label needs a plain new name", () => {
  assert.equal(labelProblem("docs", ["bug"]), null);
  assert.notEqual(labelProblem("  ", []), null);
  assert.notEqual(labelProblem("a,b", []), null);
  assert.notEqual(labelProblem("x".repeat(51), []), null);
  assert.notEqual(labelProblem("bug", ["bug"]), null);
});

test("a reviewer is a username who is not the author or already asked", () => {
  assert.equal(loginProblem("@ada", [], "zain"), null);

  for (const bad of ["", "-x", "a b", "a--b", "--help"]) {
    assert.notEqual(loginProblem(bad, [], "zain"), null, bad);
  }

  assert.notEqual(loginProblem("Zain", [], "zain"), null);
  assert.notEqual(loginProblem("ADA", ["ada"], "zain"), null);
});

test("each change is one write that names only what changes", () => {
  assert.deepEqual(labelWrite(" docs ", true), { kind: "labels", add: ["docs"], remove: [] });
  assert.deepEqual(labelWrite("bug", false), { kind: "labels", add: [], remove: ["bug"] });
  assert.deepEqual(reviewerWrite("@ada", true), { kind: "reviewers", logins: ["ada"], on: true });
});

test("suggestions leave out what is already on", () => {
  assert.deepEqual(suggestions(["a", "b"], ["a"]), ["b"]);
});
