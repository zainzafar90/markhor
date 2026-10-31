import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";
import type { MdBlock } from "../parse/markdown-tree.ts";
import { tableCsv, tableMarkdown } from "./rich-table-text.ts";

type Table = Extract<MdBlock, { kind: "table" }>;

function tableOf(source: string): Table {
  const block = parseMarkdown(source, false).blocks[0];

  assert.ok(block?.kind === "table");

  return block;
}

const SAMPLE = "| Name | Qty |\n| :--- | --: |\n| **bolt** | 3 |\n| a \\| b | `x` |";

test("Copy as Markdown rebuilds the table with alignment and inline marks", () => {
  assert.equal(
    tableMarkdown(tableOf(SAMPLE)),
    "| Name | Qty |\n| :--- | ---: |\n| **bolt** | 3 |\n| a \\| b | `x` |",
  );
});

test("Copy as Markdown keeps centre alignment and links", () => {
  const table = tableOf("| a | b |\n| :-: | --- |\n| [t](https://x.dev/) | y |");

  assert.equal(tableMarkdown(table), "| a | b |\n| :---: | --- |\n| [t](https://x.dev/) | y |");
});

test("Copy as CSV writes plain text, one line per row", () => {
  assert.equal(tableCsv(tableOf(SAMPLE)), "Name,Qty\nbolt,3\na | b,x");
});

test("CSV quotes commas, quotes and line breaks, so cells never split", () => {
  const table = tableOf('| a | b |\n| - | - |\n| x, y | say "hi" |\n| l1<br>l2 | z |');

  assert.equal(tableCsv(table), 'a,b\n"x, y","say ""hi"""\n"l1\nl2",z');
});

test("CSV defuses spreadsheet formulas, so a pasted cell cannot run", () => {
  const table = tableOf("| a |\n| - |\n| =SUM(A1) |\n| @cmd |\n| +1+1 |\n| -5 |\n| 3.50 |");

  assert.equal(tableCsv(table), "a\n'=SUM(A1)\n'@cmd\n'+1+1\n-5\n3.50");
});

test("Copy as Markdown preserves literal inline punctuation when parsed again", () => {
  const source =
    String.raw`| literal |` + "\n| --- |\n" + String.raw`| \*a\* \_b\_ \[c\] \\d \~e\~ |`;
  const table = tableOf(source);
  const copied = tableOf(tableMarkdown(table));

  assert.deepEqual(copied.rows, table.rows);
});

test("literal brackets and entity-looking text remain literal in copied tables", () => {
  const table: Table = {
    kind: "table",
    align: [null],
    head: [[{ kind: "text", text: "literal" }]],
    rows: [[[{ kind: "text", text: "[x] &copy;" }]]],
  };

  assert.deepEqual(tableOf(tableMarkdown(table)).rows, table.rows);
});
