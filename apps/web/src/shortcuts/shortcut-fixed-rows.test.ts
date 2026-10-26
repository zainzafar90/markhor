import assert from "node:assert/strict";
import { test } from "node:test";

import { checkCollision } from "./shortcut-collision.ts";
import { parseCombo } from "./shortcut-combo.ts";
import { fixedRows } from "./shortcut-fixed-rows.ts";
import { defaultBindings } from "./shortcut-actions.ts";

const MAC_APP = { platform: "mac", desktopApp: true } as const;
const MAC_TAB = { platform: "mac", desktopApp: false } as const;
const OTHER_TAB = { platform: "other", desktopApp: false } as const;

test("every fixed key shown is one no action may take, so the list cannot drift from the checks", () => {
  for (const env of [MAC_APP, MAC_TAB, OTHER_TAB]) {
    for (const row of fixedRows(env)) {
      const parsed = parseCombo(row.keys, env.platform);

      assert.ok(parsed.ok, row.label);

      const verdict = checkCollision(parsed.combo, "chat.new", defaultBindings(env.platform), env);

      assert.equal(verdict.kind, "refused", `${row.label} on ${env.platform}`);
    }
  }
});

test("Enter to send and Shift+Enter for a new line are listed", () => {
  const labels = fixedRows(MAC_TAB).map((row) => row.label);

  assert.ok(labels.includes("Send"));
  assert.ok(labels.includes("New line"));
});

test("Command Enter in comment and edit boxes is listed as fixed", () => {
  const row = fixedRows(MAC_TAB).find((each) => each.keys === "Mod+Enter");

  assert.match(row?.label ?? "", /comment and edit boxes/);
});

test("the mac system keys are listed on a mac and not elsewhere", () => {
  const mac = fixedRows(MAC_TAB).map((row) => row.keys);
  const other = fixedRows(OTHER_TAB).map((row) => row.keys);

  assert.ok(mac.includes("Mod+Q"));
  assert.ok(mac.includes("Mod+H"));
  assert.equal(other.includes("Mod+Q"), false);
});

test("closing the window is a fixed key only in the desktop app", () => {
  assert.ok(fixedRows(MAC_APP).some((row) => row.keys === "Mod+W"));
  assert.equal(
    fixedRows(MAC_TAB).some((row) => row.keys === "Mod+W"),
    false,
  );
});
