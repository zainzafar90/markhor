import assert from "node:assert/strict";
import { test } from "node:test";

import { actionsVisible, type RowSignals } from "./message-row-visibility.ts";

const idle: RowSignals = {
  hover: false,
  focus: false,
  revealed: false,
  menuOpen: false,
};

test("actions rest hidden on an older message", () => {
  assert.equal(actionsVisible(idle), false);
});

test("hover and keyboard focus each show them", () => {
  for (const key of ["hover", "focus"] as const) {
    assert.equal(actionsVisible({ ...idle, [key]: true }), true, key);
  }
});

test("a tapped reveal and an open menu keep them shown", () => {
  assert.equal(actionsVisible({ ...idle, revealed: true }), true);
  assert.equal(actionsVisible({ ...idle, menuOpen: true }), true);
});
