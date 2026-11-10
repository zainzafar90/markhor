import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrListRow } from "../../../contract/git/pull-request-list-contract.ts";
import { applyRowFilter, NO_ROW_FILTER, rowFilterActive, seenAuthors } from "./pr-row-filter.ts";

const rows = [
  { number: 12, author: "ana", head_branch: "feat/search", base_branch: "main" },
  { number: 120, author: "bo", head_branch: "fix/login", base_branch: "release" },
  { number: 7, author: "ana", head_branch: "chore/ci", base_branch: "main" },
] as PrListRow[];

test("no filter keeps every row and is inactive", () => {
  assert.equal(applyRowFilter(rows, NO_ROW_FILTER).length, 3);
  assert.equal(rowFilterActive(NO_ROW_FILTER), false);
  assert.equal(rowFilterActive({ author: null, reference: "  " }), false);
});

test("author keeps only that author", () => {
  const found = applyRowFilter(rows, { author: "ana", reference: "" });

  assert.deepEqual(
    found.map((row) => row.number),
    [12, 7],
  );
});

test("a number reference matches by number prefix, with or without hash", () => {
  assert.deepEqual(
    applyRowFilter(rows, { author: null, reference: "#12" }).map((row) => row.number),
    [12, 120],
  );
  assert.deepEqual(
    applyRowFilter(rows, { author: null, reference: "7" }).map((row) => row.number),
    [7],
  );
});

test("a text reference matches head or base branch, ignoring case", () => {
  assert.deepEqual(
    applyRowFilter(rows, { author: null, reference: "SEARCH" }).map((row) => row.number),
    [12],
  );
  assert.deepEqual(
    applyRowFilter(rows, { author: null, reference: "release" }).map((row) => row.number),
    [120],
  );
});

test("author and reference combine", () => {
  assert.deepEqual(applyRowFilter(rows, { author: "bo", reference: "#12" }).length, 1);
  assert.equal(applyRowFilter(rows, { author: "ana", reference: "login" }).length, 0);
});

test("authors come from rows, sorted, with the chosen one kept", () => {
  assert.deepEqual(seenAuthors(rows, "zed"), ["ana", "bo", "zed"]);
  assert.deepEqual(seenAuthors([], null), []);
});
