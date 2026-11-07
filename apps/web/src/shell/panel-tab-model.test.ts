import assert from "node:assert/strict";
import { test } from "node:test";

import { neighborTab, TAB_ORDER } from "./panel-tab-model.ts";

test("tabs run Details, Terminal, Diff, Preview, Files", () => {
  assert.deepEqual(
    TAB_ORDER.map((tab) => tab.label),
    ["Details", "Terminal", "Diff", "Preview", "Files"],
  );
});

test("arrow neighbours wrap at both ends", () => {
  assert.equal(neighborTab("panel", -1), "files");
  assert.equal(neighborTab("files", 1), "panel");
  assert.equal(neighborTab("terminal", 1), "diff");
});
