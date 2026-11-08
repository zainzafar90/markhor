import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const BUILDER_FILES = [
  "share-html.ts",
  "share-html-markdown.ts",
  "share-html-escape.ts",
  "share-html-style.ts",
];

test("the page builder reuses parsed replies and never bundles the Markdown parser", () => {
  for (const file of BUILDER_FILES) {
    const source = readFileSync(join(import.meta.dirname, file), "utf8");

    assert.doesNotMatch(source, /markdown-parse(?!\w*-)|mdast|micromark/, file);
  }
});
