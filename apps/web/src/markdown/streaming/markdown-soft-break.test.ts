import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";

const css = readFileSync(new URL("../../styles/markdown.css", import.meta.url), "utf8");

test("the parser keeps a soft break as a newline in the text", () => {
  const blocks = JSON.stringify(parseMarkdown("rename the field\nupdate the tests", false));

  assert.ok(blocks.includes("rename the field\\nupdate the tests"));
});

test("paragraph, list and table text keeps newlines, code blocks do not change", () => {
  const rule = /\.markdown :is\(([^)]*)\)\s*\{([^}]*)\}/.exec(css);

  assert.ok(rule, "a soft-break rule exists");
  assert.match(rule[2] ?? "", /white-space:\s*pre-line/);
  assert.match(rule[1] ?? "", /\.md-paragraph/);
  assert.match(rule[1] ?? "", /li/);
  assert.ok(!(rule[1] ?? "").includes("pre"));
});
