import assert from "node:assert/strict";
import { test } from "node:test";

import { restoreRows } from "./settings-restore.ts";
import { settingRow } from "./settings-row-spec.ts";

test("every reset runs and only refusals are reported", async () => {
  const ran: string[] = [];
  const rows = [
    settingRow("general", "One", "", () => (ran.push("one"), true)),
    settingRow("general", "Two", "", async () => (ran.push("two"), false)),
    settingRow("general", "Three", ""),
    settingRow("general", "Four", "", () => {
      throw new Error("storage blocked");
    }),
    settingRow("general", "Five", "", async () => (ran.push("five"), true)),
  ];
  const warn = console.warn;

  console.warn = () => {};

  try {
    assert.deepEqual(await restoreRows(rows), ["Two", "Four"]);
  } finally {
    console.warn = warn;
  }

  assert.deepEqual(ran, ["one", "two", "five"]);
});

test("nothing to restore reports nothing", async () => {
  assert.deepEqual(await restoreRows([settingRow("about", "Plain")]), []);
});
