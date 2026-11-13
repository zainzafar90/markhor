import assert from "node:assert/strict";
import { test } from "node:test";

import { readEnvironmentInfo } from "../contract/workspace/environment-info-contract.ts";
import {
  cloneFolderName,
  cloneUrlProblem,
  displayNameProblem,
  folderNameProblem,
  hintProblem,
  keepsReferences,
} from "./project-rules.ts";

test("folder names follow the route table pattern", () => {
  assert.equal(folderNameProblem("markhor-site"), null);
  assert.equal(folderNameProblem("a.b_c-1"), null);
  assert.notEqual(folderNameProblem(""), null);
  assert.notEqual(folderNameProblem(".hidden"), null);
  assert.notEqual(folderNameProblem("-flag"), null);
  assert.notEqual(folderNameProblem("has space"), null);
  assert.notEqual(folderNameProblem("a".repeat(65)), null);
  assert.equal(folderNameProblem("a".repeat(64)), null);
});

test("display names need text, no control characters, at most 100 chars", () => {
  assert.equal(displayNameProblem("My site"), null);
  assert.notEqual(displayNameProblem("   "), null);
  assert.notEqual(displayNameProblem("tab\there"), null);
  assert.notEqual(displayNameProblem("x".repeat(101)), null);
});

test("clone URLs: https, ssh and scp style only", () => {
  assert.equal(cloneUrlProblem("https://github.com/zain/site.git"), null);
  assert.equal(cloneUrlProblem("ssh://git@host/repo"), null);
  assert.equal(cloneUrlProblem("git@github.com:zain/site.git"), null);
  assert.notEqual(cloneUrlProblem("file:///etc"), null);
  assert.notEqual(cloneUrlProblem("--upload-pack=x"), null);
  assert.notEqual(cloneUrlProblem("/local/path"), null);
  assert.equal(cloneFolderName("git@github.com:zain/site.git"), "site");
  assert.equal(cloneFolderName("https://github.com/zain/notes/"), "notes");
});

test("clone URLs: GitHub owner/repo shorthand", () => {
  assert.equal(cloneUrlProblem("zain/site"), null);
  assert.equal(cloneUrlProblem("Z_1.a/my-repo.git"), null);
  assert.equal(cloneFolderName("zain/site"), "site");

  for (const bad of ["-x/y", "x/.y", "a/b/c", "../x", "a/", "/b"]) {
    assert.notEqual(cloneUrlProblem(bad), null, bad);
  }
});

test("hints stay on one line and under the cap", () => {
  assert.equal(hintProblem("cards live in src/components"), null);
  assert.notEqual(hintProblem("two\nlines"), null);
  assert.notEqual(hintProblem("x".repeat(201)), null);
});

function environment(extra: Record<string, unknown>): ReturnType<typeof readEnvironmentInfo> {
  return readEnvironmentInfo({
    environment_id: "01920000-0000-7000-8000-00000000e001",
    journal_generation: 1,
    seq: 9,
    harnesses: ["claude", "cursor"],
    ...extra,
  });
}

test("a harness the server leaves out of the list gets no reference editor", () => {
  const listed = environment({ reference_harnesses: ["claude"] });

  assert.equal(keepsReferences(listed, "claude"), true);
  assert.equal(keepsReferences(listed, "cursor"), false);
});

test("an older server that does not say keeps the editor for every harness", () => {
  const older = environment({});

  assert.equal(older.reference_harnesses, undefined);
  assert.equal(keepsReferences(older, "cursor"), true);
  assert.equal(keepsReferences(null, "cursor"), true);
});
