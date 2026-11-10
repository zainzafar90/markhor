import assert from "node:assert/strict";
import { test } from "node:test";

import { SETTINGS_ROWS } from "../../settings/registry/settings-registry.ts";
import { rankItems } from "../palette-rank.ts";
import { settingRowItems } from "./palette-settings-rows.ts";

const CONTEXT = { frecency: new Map(), now: Date.parse("2026-11-10T12:00:00Z") };
const ITEMS = settingRowItems(SETTINGS_ROWS);

function found(query: string): string[] {
  return rankItems(ITEMS, query, CONTEXT).map((item) => item.label);
}

test("every registered row becomes one palette item that opens its section and row", () => {
  assert.equal(ITEMS.length, SETTINGS_ROWS.length);

  ITEMS.forEach((item, at) => {
    const row = SETTINGS_ROWS[at];

    assert.deepEqual(item.target, { kind: "setting", section: row?.section, anchor: row?.anchor });
  });
});

test("a row is found by its label, its keywords and its section", () => {
  assert.ok(found("roundness").includes("Roundness"));
  assert.ok(found("corners").includes("Roundness"));
  assert.ok(found("light dark").includes("Appearance"));
  assert.ok(found("voice").includes("Play short tones"));
});

test("a query that matches nothing finds no row", () => {
  assert.deepEqual(found("zzzzqq"), []);
});
