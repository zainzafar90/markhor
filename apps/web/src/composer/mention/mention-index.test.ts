import assert from "node:assert/strict";
import { test } from "node:test";

import { MENTION_LIMIT, mentionIndex, mentionInsert, rankMentions } from "./mention-index.ts";

const FILES = ["README.md", "src/a b/file.ts", "src/main.tsx", "src/lib/domain.ts", "docs/main.md"];
const index = mentionIndex(FILES);
const paths = (query: string): string[] => rankMentions(index, query).entries.map((e) => e.path);

test("folders are derived from file paths and end with a slash", () => {
  assert.deepEqual(
    index.filter((entry) => entry.folder).map((entry) => entry.path),
    ["docs/", "src/", "src/a b/", "src/lib/"],
  );
});

test("a file name prefix outranks a match inside a word", () => {
  assert.deepEqual(paths("main"), ["src/main.tsx", "docs/main.md", "src/lib/domain.ts"]);
});

test("a query with a space still finds a path that holds one", () => {
  assert.deepEqual(paths("a b/fi"), ["src/a b/file.ts"]);
});

test("a folder path lists that folder before same-named folders deeper down", () => {
  const nested = mentionIndex(["server/src/main.rs", "src/app.ts", "src/lib/x.ts"]);
  const shown = rankMentions(nested, "src/").entries.map((entry) => entry.path);

  assert.deepEqual(shown.slice(0, 3), ["src/", "src/lib/", "src/app.ts"]);
  assert.equal(shown.includes("server/src/"), true);
});

test("an empty query lists the top level only", () => {
  assert.deepEqual(paths(""), ["docs/", "src/", "README.md"]);
});

test("subsequence matches rank below contiguous matches", () => {
  const items = mentionIndex(["src/use-mention-rows.ts", "src/umr.ts"]);

  assert.deepEqual(
    rankMentions(items, "umr").entries.map((item) => item.path),
    ["src/umr.ts", "src/use-mention-rows.ts"],
  );
});

test("big folders are cut at the limit and say there is more", () => {
  const many = mentionIndex(Array.from({ length: 30_000 }, (_, at) => `pkg/f${at}.ts`));
  const ranked = rankMentions(many, "f1");

  assert.equal(ranked.entries.length, MENTION_LIMIT);
  assert.equal(ranked.more, true);
});

test("a picked file ends the mention, a folder keeps it open, spaces get quotes", () => {
  const [folder, spaced] = [index[1], index.find((entry) => entry.path === "src/a b/file.ts")];

  assert.equal(folder && mentionInsert(folder), "@src/");
  assert.equal(spaced && mentionInsert(spaced), '@"src/a b/file.ts" ');
});
