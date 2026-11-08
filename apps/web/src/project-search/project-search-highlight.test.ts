import assert from "node:assert/strict";
import { test } from "node:test";

import { fileIndex, scanFileRefs } from "../file-links/file-link-scan.ts";
import { linkSegments, splitMatches } from "./project-search-highlight.ts";
import { parseInput, type ParsedQuery, type SearchInput } from "./project-search-queries.ts";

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
const INDEX = fileIndex("/repo", ["src/a.ts", "src/b.ts"]);
const QUERY: ParsedQuery = {
  text: "a.ts",
  within: null,
  caseSensitive: false,
  wholeWord: false,
  regex: false,
};

function segments(text: string) {
  return linkSegments(splitMatches(text, QUERY), scanFileRefs(text, INDEX));
}

test("a listed path in a snippet becomes a link carrying its own line", () => {
  const found = segments("see src/b.ts:42 here");

  assert.deepEqual(
    found.map((part) => part.text),
    ["see ", "src/b.ts:42", " here"],
  );
  assert.equal(found[1]?.ref?.path, "src/b.ts");
  assert.equal(found[1]?.ref?.line, 42);
  assert.equal(found[0]?.ref, null);
});

test("a match inside a path keeps its mark and the link on both sides", () => {
  const found = segments("import src/a.ts");
  const linked = found.filter((part) => part.ref !== null);

  assert.equal(linked.map((part) => part.text).join(""), "src/a.ts");
  assert.ok(linked.some((part) => part.match));
  assert.equal(found.map((part) => part.text).join(""), "import src/a.ts");
});

test("an unlisted path stays plain text", () => {
  assert.ok(segments("src/none.ts").every((part) => part.ref === null));
});
