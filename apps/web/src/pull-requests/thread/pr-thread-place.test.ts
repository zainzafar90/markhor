import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import { patchLines } from "../../git/diff-patch.ts";
import { placeThreads } from "./pr-thread-place.ts";

const PATCH = "@@ -1,2 +1,3 @@\n keep\n-old\n+new\n+added\n";

function thread(id: string, over: Partial<PrThread>): PrThread {
  return {
    id,
    path: "a.ts",
    line: 2,
    start_line: null,
    side: "right",
    outdated: false,
    resolved: false,
    can_resolve: true,
    comments: [],
    comments_cut: { shown: 0, total: 0 },
    ...over,
  };
}

test("a right side thread sits under the line with that new number", () => {
  const lines = patchLines(PATCH);
  const placed = placeThreads(lines, [thread("t", { line: 2, side: "right" })]);
  const at = [...placed.inline.keys()];

  assert.equal(lines[at[0] ?? -1]?.text, "new");
  assert.equal(placed.top.length, 0);
});

test("a left side thread sits under the removed line, never an added one", () => {
  const lines = patchLines(PATCH);
  const placed = placeThreads(lines, [thread("t", { line: 2, side: "left" })]);
  const at = [...placed.inline.keys()];

  assert.equal(lines[at[0] ?? -1]?.kind, "del");
});

test("an outdated thread goes to the top of its file, labelled outdated", () => {
  const placed = placeThreads(patchLines(PATCH), [thread("t", { outdated: true })]);

  assert.equal(placed.inline.size, 0);
  assert.deepEqual(
    placed.top.map((each) => each.why),
    ["outdated"],
  );
});

test("a thread whose line is not in the shown hunks goes to the top, not lost", () => {
  const placed = placeThreads(patchLines(PATCH), [thread("t", { line: 90 })]);

  assert.deepEqual(
    placed.top.map((each) => each.why),
    ["not_shown"],
  );
});

test("a thread with no line any more goes to the top as not shown", () => {
  const placed = placeThreads(patchLines(PATCH), [thread("t", { line: null })]);

  assert.equal(placed.top[0]?.why, "not_shown");
});
