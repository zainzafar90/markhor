import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { SETTINGS_GROUPS, SETTINGS_SECTIONS } from "../page/settings-sections.ts";
import { SETTINGS_ROWS, canRestore, rowsOf } from "./settings-registry.ts";
import { rowAnchor, settingRow } from "./settings-row-spec.ts";

const SECTION_DIR = join(import.meta.dirname, "..", "sections");
const SOURCE = readdirSync(SECTION_DIR, { recursive: true, encoding: "utf8" })
  .filter((name) => name.endsWith(".tsx"))
  .map((name) => readFileSync(join(SECTION_DIR, name), "utf8"))
  .join("\n");

test("anchors are lowercase words joined by dashes", () => {
  assert.equal(rowAnchor("Math between single dollar signs"), "math-between-single-dollar-signs");
  assert.equal(
    rowAnchor("Use my browser's speech recognition"),
    "use-my-browser-s-speech-recognition",
  );
  assert.equal(settingRow("general", "Roundness").anchor, "roundness");
});

test("no two rows share an anchor", () => {
  const anchors = SETTINGS_ROWS.map((row) => row.anchor);

  assert.deepEqual(anchors, [...new Set(anchors)]);
});

test("every row names a real section and a title the section renders", () => {
  const ids = SETTINGS_SECTIONS.map((section) => section.id);

  for (const row of SETTINGS_ROWS) {
    assert.ok(ids.includes(row.section), row.label);
    assert.ok(
      SOURCE.includes(`title="${row.label}"`) || SOURCE.includes(`title: "${row.label}"`),
      `no row titled ${row.label}`,
    );
  }
});

test("each section sits in exactly one nav group", () => {
  const grouped = SETTINGS_GROUPS.flatMap((group) => group.sections);

  assert.deepEqual(grouped.toSorted(), SETTINGS_SECTIONS.map((section) => section.id).toSorted());
});

test("rowsOf filters by section and canRestore sees resets", () => {
  assert.ok(rowsOf("appearance").every((row) => row.section === "appearance"));
  assert.equal(canRestore("appearance"), true);
  assert.equal(canRestore("about"), false);
  assert.equal(canRestore(null), true);
});
