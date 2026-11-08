import assert from "node:assert/strict";
import { test } from "node:test";

import { globalRow } from "./shortcut-global-key.ts";

test("a set system-wide key is shown under its label", () => {
  assert.deepEqual(globalRow("Alt+Shift+Z"), {
    label: "Focus Markhor (system-wide)",
    shown: "Alt+Shift+Z",
  });
});

test("an unset or blank key shows no row", () => {
  assert.equal(globalRow(null), null);
  assert.equal(globalRow("  "), null);
});
