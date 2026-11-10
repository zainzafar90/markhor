import assert from "node:assert/strict";
import { test } from "node:test";

import {
  labelProblem,
  labelWrite,
  loginProblem,
  repoOwner,
  reviewerProblem,
  reviewerWrite,
  splitReviewers,
  suggestions,
  teamOptions,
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

test("a typed org/slug is a team of the owner org; anything else is a login", () => {
  assert.deepEqual(splitReviewers("acme/core", "acme"), { logins: [], team_slugs: ["core"] });
  assert.deepEqual(splitReviewers("@ACME/core", "acme"), { logins: [], team_slugs: ["core"] });
  assert.deepEqual(splitReviewers("ada", "acme"), { logins: ["ada"], team_slugs: [] });
  assert.deepEqual(splitReviewers("other/core", "acme"), {
    logins: ["other/core"],
    team_slugs: [],
  });
  assert.deepEqual(splitReviewers("acme/core", null), { logins: ["acme/core"], team_slugs: [] });
});

test("a team pick sends team_slugs and a person pick keeps the old body", () => {
  assert.deepEqual(reviewerWrite("acme/core", true, "acme"), {
    kind: "reviewers",
    logins: [],
    team_slugs: ["core"],
    on: true,
  });
  assert.deepEqual(reviewerWrite("@ada", false, "acme"), {
    kind: "reviewers",
    logins: ["ada"],
    on: false,
  });
});

test("team options read org/slug and a team is checked as a slug", () => {
  assert.deepEqual(teamOptions("acme", [{ slug: "core" }]), ["acme/core"]);
  assert.equal(reviewerProblem("acme/core", [], "zain", "acme"), null);
  assert.notEqual(reviewerProblem("acme/Bad Slug", [], "zain", "acme"), null);
  assert.notEqual(reviewerProblem("zain", [], "zain", "acme"), null);
});

test("a repo's owner is the org a requested team removes under", () => {
  assert.equal(repoOwner("zain/site"), "zain");
  assert.equal(repoOwner("site"), null);
  assert.deepEqual(reviewerWrite("zain/core", false, repoOwner("zain/site")), {
    kind: "reviewers",
    logins: [],
    team_slugs: ["core"],
    on: false,
  });
});
