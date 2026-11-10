import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import { prInsert, prMatches } from "./pr-items.ts";

const row = (number: number, title: string): PrListRow =>
  ({ number, title, url: `https://github.com/o/r/pull/${number}` }) as PrListRow;

const ROWS = [row(12, "Fix login"), row(120, "Add [x] export"), row(7, "Login page 12")];

test("a number query matches numbers by prefix, not titles", () => {
  assert.deepEqual(
    prMatches(ROWS, "12").map((r) => r.number),
    [12, 120],
  );
});

test("a text query matches titles and an empty one lists all", () => {
  assert.deepEqual(
    prMatches(ROWS, "LOGIN").map((r) => r.number),
    [12, 7],
  );
  assert.equal(prMatches(ROWS, "").length, 3);
});

test("the insert is a link with a one-line title", () => {
  assert.equal(
    prInsert(row(120, "Add [x]\nexport")),
    "[#120 Add  x export](https://github.com/o/r/pull/120) ",
  );
});
