import assert from "node:assert/strict";
import { test } from "node:test";

import { Virtualizer } from "@tanstack/react-virtual";

import { groupSlots } from "../tool/tool-groups.ts";
import { withBlockRevealed, withGroupClosed, withGroupOpen } from "../tool/tool-group-open.ts";
import { rowIndexOf, staggers, transcriptRows, type OpenGroups } from "./transcript-rows.ts";

const NONE: OpenGroups = new Map();

function toolRun(count: number): string[] {
  return Array.from({ length: count }, (_, index) => `tool:r:${index}`);
}

function mounted(rowCount: number): number {
  const virtualizer = new Virtualizer<Element, Element>({
    count: rowCount,
    getScrollElement: () => null,
    estimateSize: () => 30,
    initialRect: { width: 760, height: 800 },
    observeElementRect: () => undefined,
    observeElementOffset: () => undefined,
    scrollToFn: () => undefined,
    overscan: 6,
  });

  return virtualizer.getVirtualItems().length;
}

test("a closed group of 1,000 tools is one row, so hidden members never mount", () => {
  const order = ["cmd:a", ...toolRun(1_000), "txt:r:0"];
  const rows = transcriptRows(order, groupSlots(order), NONE);

  assert.deepEqual(
    rows.map((row) => row.kind),
    ["block", "group", "block"],
  );
  assert.equal(mounted(rows.length), 3);
});

test("an open group lists each member as its own row, so only visible ones mount", () => {
  const order = ["cmd:a", ...toolRun(1_000), "txt:r:0"];
  const slots = groupSlots(order);
  const open = withGroupOpen(NONE, slots, "tool:r:0", 1, () => true);
  const rows = transcriptRows(order, slots, open);

  assert.equal(rows.length, 1_003);
  assert.equal(rows[2]?.kind, "member");
  assert.ok(mounted(rows.length) < 50);
});

test("a search jump into a closed group opens it, so the target row exists to scroll to", () => {
  const order = ["cmd:a", ...toolRun(5), "txt:r:0"];
  const slots = groupSlots(order);
  const open = withBlockRevealed(NONE, slots, "tool:r:3", 1, () => true);
  const rows = transcriptRows(order, slots, open);
  const index = rowIndexOf(rows, "tool:r:3");

  assert.equal(rows[index]?.kind, "member");
  assert.equal(
    withBlockRevealed(open, slots, "tool:r:3", 2, () => true),
    open,
  );
  assert.equal(
    withBlockRevealed(NONE, slots, "txt:r:0", 1, () => true),
    NONE,
  );
});

test("an open group stays open when older tools prepend, since any member keeps it open", () => {
  const before = ["tool:r:5", "tool:r:6", "txt:r:0"];
  const open = withGroupOpen(NONE, groupSlots(before), "tool:r:5", 1, () => true);
  const after = ["cmd:a", "tool:r:3", "tool:r:4", ...before];
  const rows = transcriptRows(after, groupSlots(after), open);

  assert.deepEqual(
    rows.map((row) => row.kind),
    ["block", "group", "member", "member", "member", "member", "block"],
  );
  assert.equal(rowIndexOf(rows, "tool:r:5"), 4);
});

test("an anchor on a folded block resolves to its group row, so prepends keep position", () => {
  const order = ["tool:r:3", "tool:r:4", "tool:r:5", "txt:r:0"];
  const rows = transcriptRows(order, groupSlots(order), NONE);

  assert.equal(rowIndexOf(rows, "tool:r:5"), 0);
  assert.equal(rowIndexOf(rows, "txt:r:0"), 1);
  assert.equal(rowIndexOf(rows, "tool:r:9"), -1);
});

test("only a fresh open's first rows stagger, so a 100-row group is readable at once", () => {
  assert.equal(staggers(0, 1_000, 1_010), true);
  assert.equal(staggers(7, 1_000, 1_010), true);
  assert.equal(staggers(8, 1_000, 1_010), false);
  assert.equal(staggers(99, 1_000, 1_010), false);
  assert.equal(staggers(0, 1_000, 2_000), false);
});

test("open state drops blocks no longer loaded and closes by any member, so it stays bounded", () => {
  const order = ["tool:r:0", "tool:r:1", "txt:r:0", "tool:r:2", "tool:r:3"];
  const slots = groupSlots(order);
  const stale: OpenGroups = new Map([["tool:old:0", 1]]);
  const open = withGroupOpen(stale, slots, "tool:r:2", 2, (id) => order.includes(id));

  assert.deepEqual([...open.keys()], ["tool:r:2"]);
  assert.equal(withGroupClosed(open, slots, "tool:r:2").size, 0);
});
