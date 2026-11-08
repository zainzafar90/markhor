import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrFile } from "../../contract/git/pull-request-detail-contract.ts";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import { patchLines } from "../../git/diff-patch.ts";
import { anchoringOf, type Anchoring } from "./pr-review-reanchor.ts";

const PATCH = [
  "@@ -1,3 +1,3 @@",
  " keep",
  "-old",
  "+new",
  " tail",
  "@@ -20,2 +20,2 @@",
  " far",
  "+added",
].join("\n");

function comment(over: Partial<PrLineComment>): PrLineComment {
  return { path: "src/a.ts", line: 2, start_line: null, side: "right", body: "x", ...over };
}

function file(path: string): PrFile {
  return {
    path,
    old_path: null,
    status: "modified",
    additions: 1,
    deletions: 1,
    binary: false,
    too_large: false,
  };
}

function check(over: Partial<PrLineComment>, patch: string | null = PATCH): Anchoring {
  const lines = patch === null ? null : patchLines(patch);

  return anchoringOf(comment(over), [file("src/a.ts")], lines);
}

test("a line still inside a hunk of the new diff stays anchored", () => {
  assert.equal(check({ line: 2 }), "in_diff");
  assert.equal(check({ line: 21 }), "in_diff");
});

test("a deleted line is found on the left side only", () => {
  assert.equal(check({ line: 2, side: "left" }), "in_diff");
  assert.equal(check({ line: 3, side: "right" }), "in_diff");
  assert.equal(check({ line: 3, side: "left" }), "in_diff");
});

test("a line the new diff no longer covers is outdated", () => {
  assert.equal(check({ line: 9 }), "outdated");
  assert.equal(check({ line: 4, side: "left" }), "outdated");
});

test("a range that crosses hunks is outdated because hosts refuse it", () => {
  assert.equal(check({ start_line: 1, line: 21 }), "outdated");
  assert.equal(check({ start_line: 1, line: 3 }), "in_diff");
});

test("a file the pull request no longer touches is outdated", () => {
  assert.equal(anchoringOf(comment({ path: "src/gone.ts" }), [file("src/a.ts")], null), "outdated");
});

test("a patch that could not be read is unchecked, never called outdated", () => {
  assert.equal(check({ line: 2 }, null), "unchecked");
});
