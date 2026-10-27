import assert from "node:assert/strict";
import { test } from "node:test";

import {
  capRows,
  compactRows,
  diffLines,
  MAX_DIFF_CELLS,
  type CompactRow,
  type DiffRow,
} from "./file-editor-diff.ts";

const MARK = { same: " ", add: "+", del: "-" } as const;

function summary(rows: readonly DiffRow[]): string[] {
  return rows.map((row) => `${MARK[row.kind]}${row.text}`);
}

function same(text: string): DiffRow {
  return { kind: "same", text };
}

test("equal text is all unchanged rows", () => {
  assert.deepEqual(summary(diffLines("a\nb\n", "a\nb\n")), [" a", " b"]);
});

test("a changed middle line shows as one removal and one addition", () => {
  assert.deepEqual(summary(diffLines("a\nb\nc\n", "a\nB\nc\n")), [" a", "-b", "+B", " c"]);
});

test("added and removed lines at both ends are found", () => {
  assert.deepEqual(summary(diffLines("b\nc\n", "a\nb\n")), ["+a", " b", "-c"]);
});

test("a missing final newline is not a changed line", () => {
  assert.deepEqual(summary(diffLines("a\nb", "a\nb\n")), [" a", " b"]);
});

test("empty against text is all additions and the reverse all removals", () => {
  assert.deepEqual(summary(diffLines("", "a\nb\n")), ["+a", "+b"]);
  assert.deepEqual(summary(diffLines("a\nb\n", "")), ["-a", "-b"]);
});

test("two big different files fall back to remove-all then add-all instead of freezing", () => {
  const side = Math.ceil(Math.sqrt(MAX_DIFF_CELLS)) + 10;
  const left = Array.from({ length: side }, (_, at) => `l${at}`).join("\n");
  const right = Array.from({ length: side }, (_, at) => `r${at}`).join("\n");
  const rows = diffLines(left, right);

  assert.equal(rows.length, side * 2);
  assert.equal(rows[0]?.kind, "del");
  assert.equal(rows[side]?.kind, "add");
});

test("identical big files are still found equal without the table", () => {
  const text = Array.from({ length: 5000 }, (_, at) => `line ${at}`).join("\n");

  assert.ok(diffLines(text, text).every((row) => row.kind === "same"));
});

test("compacting keeps changed rows with context and folds the long runs between", () => {
  const all: DiffRow[] = [
    ...Array.from({ length: 10 }, (_, at) => same(`a${at}`)),
    { kind: "add", text: "new" },
    ...Array.from({ length: 10 }, (_, at) => same(`b${at}`)),
  ];
  const rows = compactRows(all, 2);

  assert.deepEqual(rows[0], { kind: "skip", count: 8 });
  assert.equal(rows.length, 1 + 2 + 1 + 2 + 1);
  assert.deepEqual(rows.at(-1), { kind: "skip", count: 8 });
});

test("compacting identical text folds everything into one skip", () => {
  const all = diffLines("a\nb\nc\n", "a\nb\nc\n");

  assert.deepEqual(compactRows(all, 2), [{ kind: "skip", count: 3 }]);
});

test("a huge diff shows only the first rows and counts the rest", () => {
  const rows: CompactRow[] = Array.from({ length: 5 }, (_, at) => ({
    kind: "add",
    text: `r${at}`,
  }));

  assert.deepEqual(capRows(rows, 3), { shown: rows.slice(0, 3), hidden: 2 });
  assert.deepEqual(capRows(rows, 9), { shown: rows, hidden: 0 });
});
