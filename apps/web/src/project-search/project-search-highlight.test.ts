import assert from "node:assert/strict";
import { test } from "node:test";

import { splitMatches } from "./project-search-highlight.ts";
import { parseInput, type SearchInput } from "./project-search-queries.ts";

function spans(line: string, raw: string, over: Partial<SearchInput> = {}) {
  const input: SearchInput = {
    raw,
    caseSensitive: false,
    wholeWord: false,
    regex: false,
    ...over,
  };

  return splitMatches(line, parseInput(input)).map((span) =>
    span.match ? `[${span.text}]` : span.text,
  );
}

test("plain text matches ignoring case and treats regex characters as text", () => {
  assert.deepEqual(spans("Call a.b() and A.B()", "a.b("), [
    "Call ",
    "[a.b(]",
    ") and ",
    "[A.B(]",
    ")",
  ]);
  assert.deepEqual(spans("axb", "a.b"), ["axb"]);
});

test("case-sensitive matching leaves other cases alone", () => {
  assert.deepEqual(spans("Foo foo", "foo", { caseSensitive: true }), ["Foo ", "[foo]"]);
});

test("whole word skips matches inside longer words", () => {
  assert.deepEqual(spans("cat category cat", "cat", { wholeWord: true }), [
    "[cat]",
    " category ",
    "[cat]",
  ]);
});

test("regex mode marks what the pattern matches and an invalid pattern marks nothing", () => {
  assert.deepEqual(spans("a1 b22", "[a-z]\\d+", { regex: true }), ["[a1]", " ", "[b22]"]);
  assert.deepEqual(spans("a(b", "(", { regex: true }), ["a(b"]);
});

test("an empty match never loops and a line with no match is one span", () => {
  assert.deepEqual(spans("abc", "x*", { regex: true }), ["abc"]);
  assert.deepEqual(spans("abc", "zzz"), ["abc"]);
});

test("a blank query highlights nothing", () => {
  assert.deepEqual(spans("abc", ""), ["abc"]);
});
