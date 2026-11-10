import assert from "node:assert/strict";
import { test } from "node:test";

import { NO_PR_FILTER, type PrListRow } from "../../../contract/git/pull-request-list-contract.ts";
import { cachedRows, filterActive, filterKey, filterQuery, seenLabels } from "./pr-filter-model.ts";

test("the default filter sends no params", () => {
  assert.deepEqual(Object.values(filterQuery(NO_PR_FILTER)), [null, null, null, null, null]);
  assert.equal(filterActive(NO_PR_FILTER), false);
});

test("each choice becomes one param", () => {
  const filter = {
    state: "merged",
    mine: true,
    review_requested: true,
    draft: true,
    label: "bug",
  } as const;

  assert.deepEqual(filterQuery(filter), {
    state: "merged",
    mine: "1",
    review_requested: "1",
    draft: "1",
    label: "bug",
  });
  assert.equal(filterActive(filter), true);
  assert.notEqual(filterKey(filter), filterKey(NO_PR_FILTER));
});

test("label choices come from loaded rows, sorted, with the chosen one kept", () => {
  const rows = [{ labels: ["web", "bug"] }, { labels: ["bug"] }] as PrListRow[];

  assert.deepEqual(seenLabels(rows, "gone"), ["bug", "gone", "web"]);
  assert.deepEqual(seenLabels([], null), []);
});

test("cached rows come from ok pages of any filter and skip failed ones", () => {
  const entries = [
    [["a"], { pages: [{ kind: "ok", list: { rows: [{ number: 1 }] } }, { kind: "failed" }] }],
    [["b"], undefined],
  ] as const;

  assert.deepEqual(cachedRows(entries), [{ number: 1 }]);
});
