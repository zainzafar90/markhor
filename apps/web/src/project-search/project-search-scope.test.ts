import assert from "node:assert/strict";
import { test } from "node:test";

import { parseInput, EMPTY_INPUT } from "./project-search-queries.ts";
import { scopedSearchInput } from "./project-search-scope.ts";

test("a folder becomes a leading in: filter ready for the query", () => {
  const input = scopedSearchInput(undefined, "src/api");

  assert.deepEqual(input && parseInput(input), {
    text: "",
    within: "src/api",
    caseSensitive: false,
    wholeWord: false,
    regex: false,
  });
});

test("search options the person set stay on", () => {
  const input = scopedSearchInput({ ...EMPTY_INPUT, raw: "old", regex: true }, "src");

  assert.equal(input?.regex, true);
  assert.equal(input?.raw, "in:src ");
});

test("a folder name with spaces cannot be written as a filter", () => {
  assert.equal(scopedSearchInput(undefined, "my docs"), null);
  assert.equal(scopedSearchInput(undefined, ""), null);
});
