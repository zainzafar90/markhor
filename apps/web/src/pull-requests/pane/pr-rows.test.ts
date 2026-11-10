import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import { filterRows, groupRows } from "./pr-rows.ts";

function row(number: number, over: Partial<PrListRow> = {}): PrListRow {
  return {
    number,
    url: `https://github.com/z/r/pull/${number}`,
    title: `Title ${number}`,
    author: "zain",
    head_branch: `feature/${number}`,
    base_branch: "main",
    draft: false,
    state: "open",
    labels: [],
    checks: null,
    review: null,
    additions: null,
    deletions: null,
    updated_at: "2026-10-26T08:00:00Z",
    group: "others",
    reason: null,
    ...over,
  };
}

test("rows group as needs you, yours, others and empty groups are dropped", () => {
  const groups = groupRows([
    row(1, { group: "others" }),
    row(2, { group: "needs_you" }),
    row(3, { group: "others" }),
  ]);

  assert.deepEqual(
    groups.map((group) => [group.group, group.rows.map((each) => each.number)]),
    [
      ["needs_you", [2]],
      ["others", [1, 3]],
    ],
  );
});

test("the filter matches title, branch and author without caring about case", () => {
  const rows = [
    row(1, { title: "Add the Share sheet" }),
    row(2, { head_branch: "dependabot/npm/lock" }),
    row(3, { author: "Reviewer" }),
  ];

  assert.deepEqual(
    filterRows(rows, "share").map((each) => each.number),
    [1],
  );
  assert.deepEqual(
    filterRows(rows, "DEPENDABOT").map((each) => each.number),
    [2],
  );
  assert.deepEqual(
    filterRows(rows, "reviewer").map((each) => each.number),
    [3],
  );
});

test("an empty filter keeps every row and a filter with no match keeps none", () => {
  const rows = [row(1), row(2)];

  assert.equal(filterRows(rows, "  ").length, 2);
  assert.equal(filterRows(rows, "zzz").length, 0);
});
