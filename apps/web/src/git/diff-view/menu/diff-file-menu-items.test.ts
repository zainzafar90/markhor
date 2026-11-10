import assert from "node:assert/strict";
import test from "node:test";

import { diffMenuItems } from "./diff-file-menu-items.ts";

const base = { path: "a.ts", copy() {}, editor: null, viewed: null };

test("copy is always offered", () => {
  assert.deepEqual(
    diffMenuItems(base).map((item) => item.id),
    ["copy"],
  );
});

test("editor and viewed appear when available, viewed label flips", () => {
  const on = diffMenuItems({ ...base, editor() {}, viewed: { on: true, toggle() {} } });

  assert.deepEqual(
    on.map((item) => item.id),
    ["copy", "editor", "viewed"],
  );
  assert.equal(on[2]?.label, "Mark as not viewed");
});
