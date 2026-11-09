import assert from "node:assert/strict";
import { test } from "node:test";

import {
  MAX_QUERY_CHARS,
  parseInput,
  queryProblem,
  searchKey,
  searchParams,
  settleMs,
  type SearchInput,
} from "./project-search-queries.ts";

const PLAIN: SearchInput = { raw: "", caseSensitive: false, wholeWord: false, regex: false };

function input(raw: string, over: Partial<SearchInput> = {}): SearchInput {
  return { ...PLAIN, raw, ...over };
}

test("a plain line is the query as typed, with no folder filter", () => {
  assert.deepEqual(parseInput(input(" foo bar ")), {
    text: " foo bar ",
    within: null,
    caseSensitive: false,
    wholeWord: false,
    regex: false,
  });
});

test("a leading in: token becomes the folder filter and the rest is the query", () => {
  assert.equal(parseInput(input("in:src/ui button")).within, "src/ui");
  assert.equal(parseInput(input("in:src/ui button")).text, "button");
  assert.equal(parseInput(input("in: src/ui  two words")).within, "src/ui");
  assert.equal(parseInput(input("in: src/ui  two words")).text, "two words");
});

test("in: with no query text yet filters nothing and searches nothing", () => {
  const parsed = parseInput(input("in:src/ui"));

  assert.equal(parsed.within, "src/ui");
  assert.equal(parsed.text, "");
  assert.equal(queryProblem(parsed), null);
});

test("in: later in the line is plain text", () => {
  const parsed = parseInput(input("foo in:src"));

  assert.equal(parsed.within, null);
  assert.equal(parsed.text, "foo in:src");
});

test("a query over 256 characters is refused inline and 256 is not", () => {
  assert.equal(queryProblem(parseInput(input("a".repeat(MAX_QUERY_CHARS)))), null);
  assert.match(queryProblem(parseInput(input("a".repeat(MAX_QUERY_CHARS + 1)))) ?? "", /256/);
});

test("a newline in the query is refused inline", () => {
  assert.match(queryProblem(parseInput(input("a\nb"))) ?? "", /one line/);
});

test("one or two characters wait 300 ms and longer queries wait 150 ms", () => {
  assert.equal(settleMs("a"), 300);
  assert.equal(settleMs("ab"), 300);
  assert.equal(settleMs("abc"), 150);
  assert.equal(settleMs("  a "), 300);
});

test("only the set toggles and the filter become request parameters", () => {
  const params = searchParams(parseInput(input("in:src go", { caseSensitive: true, regex: true })));

  assert.deepEqual(Object.fromEntries(params), { q: "go", case: "true", regex: "true", in: "src" });
  assert.deepEqual(Object.fromEntries(searchParams(parseInput(input("go")))), { q: "go" });
});

test("two queries with the same meaning share a key and a toggle changes it", () => {
  const base = searchKey(parseInput(input("go")));

  assert.equal(base, searchKey(parseInput(input("go"))));
  assert.notEqual(base, searchKey(parseInput(input("go", { wholeWord: true }))));
  assert.notEqual(base, searchKey(parseInput(input("in:a go"))));
});

test("the refs scope is sent only when it is on", () => {
  const off = parseInput(input("foo"));
  const on = parseInput(input("foo", { refs: true }));

  assert.equal(searchParams(off).has("refs"), false);
  assert.equal(searchParams(on).get("refs"), "true");
  assert.notEqual(searchKey(off), searchKey(on));
});
