import assert from "node:assert/strict";
import { test } from "node:test";

import { ACTIONS } from "../../../apps/web/src/shortcuts/shortcut-actions.ts";
import { KIB } from "./bench-gate-builders.ts";
import { shortcutsGates, type ShortcutsMeasured } from "./bench-gates-shortcuts.ts";
import { runShortcutLookup } from "./scenario-shortcuts-lookup.ts";

function measured(over: Partial<ShortcutsMeasured> = {}): ShortcutsMeasured {
  return {
    lookup: { bindings: 40, perLookupMs: [0.0004, 0.0005, 0.0006], hits: 10, misses: 20 },
    page: {
      coldOpenMs: 60,
      warmOpenMs: Array.from({ length: 8 }, () => 30),
      rows: ACTIONS.length,
      closedClean: true,
    },
    chunks: { gzipBytes: 2 * KIB, mainGzipBytes: 250_000, files: ["a.js", "a.css"] },
    isolation: { leaks: [], unseen: [] },
    ...over,
  };
}

function failing(over: Partial<ShortcutsMeasured>): string[] {
  return shortcutsGates(measured(over))
    .filter((gate) => !gate.pass)
    .map((gate) => gate.name);
}

test("a healthy page passes every S54 gate", () => {
  assert.deepEqual(failing({}), []);
});

test("a lookup slower than 0.05 ms fails", () => {
  const lookup = { bindings: 40, perLookupMs: [0.2, 0.2, 0.2], hits: 1, misses: 1 };

  assert.match(failing({ lookup }).join(), /Keydown lookup/);
});

test("a page that takes over 100 ms to open fails", () => {
  const page = { ...measured().page, warmOpenMs: [150, 150, 150] };

  assert.match(failing({ page }).join(), /click to painted/);
});

test("an action with no row fails", () => {
  assert.match(failing({ page: { ...measured().page, rows: ACTIONS.length - 1 } }).join(), /row/);
});

test("a lazy chunk over 15 KiB gzip fails", () => {
  const chunks = { gzipBytes: 16 * KIB, mainGzipBytes: 250_000, files: ["a.js"] };

  assert.match(failing({ chunks }).join(), /chunk, gzip/);
});

test("a page string in the first load fails, however large the entry is", () => {
  const isolation = { leaks: [{ file: "assets/index-a.js", marker: "Search" }], unseen: [] };

  assert.match(failing({ isolation }).join(), /stays out of the first load/);
});

test("a marker the lazy chunk no longer carries fails, so the check cannot pass on nothing", () => {
  const isolation = { leaks: [], unseen: ["Search"] };

  assert.match(failing({ isolation }).join(), /stays out of the first load/);
});

test("the lookup bench scans 40 bindings, hits the bound keys and misses typing", () => {
  const result = runShortcutLookup(5);

  assert.equal(result.bindings, 40);
  assert.equal(result.perLookupMs.length, 5);
  assert.ok(result.hits > 0 && result.misses > 0);
});
