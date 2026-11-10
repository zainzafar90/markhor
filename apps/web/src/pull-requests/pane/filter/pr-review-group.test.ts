import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrListRow } from "../../../contract/git/pull-request-list-contract.ts";
import {
  bucketOf,
  groupByReview,
  listGroups,
  readGroupByReview,
  writeGroupByReview,
} from "./pr-review-group.ts";

function row(number: number, review: PrListRow["review"]): PrListRow {
  return { number, review } as PrListRow;
}

test("rows group by decision in fixed order, empty groups dropped", () => {
  const groups = groupByReview([
    row(1, "review_required"),
    row(2, "approved"),
    row(3, null),
    row(4, "not_required"),
    row(5, "approved"),
  ]);

  assert.deepEqual(
    groups.map((group) => [group.bucket, group.rows.map((each) => each.number)]),
    [
      ["approved", [2, 5]],
      ["review_required", [1]],
      ["none", [3, 4]],
    ],
  );
  assert.equal(bucketOf(row(6, "changes_requested")), "changes_requested");
});

test("the choice is remembered and cleared", () => {
  const map = new Map<string, string>();
  const storage = {
    getItem: (key: string) => map.get(key) ?? null,
    setItem: (key: string, value: string) => void map.set(key, value),
    removeItem: (key: string) => void map.delete(key),
  };

  assert.equal(readGroupByReview(storage), false);
  writeGroupByReview(storage, true);
  assert.equal(readGroupByReview(storage), true);
  writeGroupByReview(storage, false);
  assert.equal(readGroupByReview(storage), false);
  assert.equal(readGroupByReview(null), false);
});

test("grouping off keeps the existing groups", () => {
  assert.deepEqual(listGroups([], false), []);
  assert.deepEqual(
    listGroups([{ number: 1, review: "approved", group: "yours" } as PrListRow], false).map(
      (group) => group.label,
    ),
    ["Yours"],
  );
});
