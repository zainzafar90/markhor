import assert from "node:assert/strict";
import { test } from "node:test";

import { delimiterFor, parseDelimited } from "./preview-csv-parse.ts";

const LIMITS = { maxRows: 100, maxColumns: 100 };

test("plain rows split on commas and any line ending", () => {
  const table = parseDelimited("a,b\r\nc,d\ne,f\r", ",", LIMITS);

  assert.deepEqual(table.rows, [
    ["a", "b"],
    ["c", "d"],
    ["e", "f"],
  ]);
});

test("quotes keep commas, doubled quotes and newlines inside one cell", () => {
  const table = parseDelimited('id,note\n1,"a, ""b""\nsecond line"\n', ",", LIMITS);

  assert.deepEqual(table.rows, [
    ["id", "note"],
    ["1", 'a, "b"\nsecond line'],
  ]);
});

test("a byte order mark, blank lines and empty cells are handled", () => {
  const table = parseDelimited("﻿a,,c\n\n,,\n", ",", LIMITS);

  assert.deepEqual(table.rows, [
    ["a", "", "c"],
    ["", "", ""],
  ]);
});

test("tab files split on tabs", () => {
  assert.equal(delimiterFor("x/DATA.TSV"), "\t");
  assert.equal(delimiterFor("x.csv"), ",");
  assert.deepEqual(parseDelimited("a\tb,c\n", "\t", LIMITS).rows, [["a", "b,c"]]);
});

test("the row cap stops early and says more follow", () => {
  const table = parseDelimited("1\n2\n3\n4\n", ",", { maxRows: 2, maxColumns: 5 });

  assert.deepEqual(table.rows, [["1"], ["2"]]);
  assert.equal(table.moreRows, true);
  assert.equal(parseDelimited("1\n2\n", ",", { maxRows: 2, maxColumns: 5 }).moreRows, false);
});

test("columns past the cap are dropped and flagged", () => {
  const table = parseDelimited("a,b,c,d\n", ",", { maxRows: 5, maxColumns: 2 });

  assert.deepEqual(table.rows, [["a", "b"]]);
  assert.equal(table.moreColumns, true);
});

test("an unterminated quote keeps the rest as one cell", () => {
  assert.deepEqual(parseDelimited('a,"b\nc', ",", LIMITS).rows, [["a", "b\nc"]]);
});
