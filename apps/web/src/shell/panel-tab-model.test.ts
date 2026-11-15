import assert from "node:assert/strict";
import { test } from "node:test";

import { neighborTab, TAB_ORDER, tabsFor } from "./panel-tab-model.ts";

test("tabs run Details, Terminal, Diff, Preview, Files", () => {
  assert.deepEqual(
    TAB_ORDER.map((tab) => tab.label),
    ["Details", "Terminal", "Diff", "Preview", "Files"],
  );
});

test("Canvas joins after Preview only when the chat has a board", () => {
  assert.deepEqual(tabsFor(false), TAB_ORDER);
  assert.deepEqual(
    tabsFor(true).map((tab) => tab.label),
    ["Details", "Terminal", "Diff", "Preview", "Canvas", "Files"],
  );
  assert.equal(neighborTab("preview", 1, tabsFor(true)), "canvas");
  assert.equal(neighborTab("preview", 1), "files");
});

test("arrow neighbours wrap at both ends", () => {
  assert.equal(neighborTab("panel", -1), "files");
  assert.equal(neighborTab("files", 1), "panel");
  assert.equal(neighborTab("terminal", 1), "diff");
});
