import assert from "node:assert/strict";
import { test } from "node:test";

import { filterPaths, FILTER_LIMIT, MAX_QUERY } from "./file-tree-filter.ts";

const PATHS = [
  "src/app/app-root.tsx",
  "src/lib/domain.ts",
  "src/main.tsx",
  "docs/main.md",
  "README.md",
];

test("letters in order match across the path", () => {
  assert.deepEqual(filterPaths(PATHS, "msx")?.paths, ["src/main.tsx"]);
});

test("a file name hit outranks the same letters spread through folders", () => {
  assert.deepEqual(filterPaths(PATHS, "main")?.paths.slice(0, 2), ["src/main.tsx", "docs/main.md"]);
});

test("case in the query and the path is ignored", () => {
  assert.deepEqual(filterPaths(PATHS, "READme")?.paths, ["README.md"]);
});

test("spaces in the query are ignored so pasted names still match", () => {
  assert.deepEqual(filterPaths(PATHS, "app root")?.paths, ["src/app/app-root.tsx"]);
});

test("an empty query is not a filter", () => {
  assert.equal(filterPaths(PATHS, "   "), null);
});

test("no match is an empty result, not a null one", () => {
  assert.deepEqual(filterPaths(PATHS, "zzz"), { paths: [], more: false });
});

test("past the limit the result says there are more and keeps the best ones", () => {
  const many = Array.from({ length: FILTER_LIMIT + 50 }, (_, n) => `dir/file-${n}.ts`);
  const result = filterPaths([...many, "file.ts"], "file");

  assert.equal(result?.paths.length, FILTER_LIMIT);
  assert.equal(result?.more, true);
  assert.equal(result?.paths[0], "file.ts");
});

test("a query longer than the cap is cut, not refused", () => {
  const long = `src${"x".repeat(MAX_QUERY)}`;

  assert.deepEqual(filterPaths(PATHS, long), { paths: [], more: false });
});
