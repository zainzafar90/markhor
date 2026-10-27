import assert from "node:assert/strict";
import { test } from "node:test";

import { isolationGate, isolationOf, isolationVerdict } from "./bench-lazy-isolation.ts";

const MARKERS = ["Search by name"];

test("a lazy string in a first-load file is a leak", () => {
  const found = isolationOf(
    { "a.js": "x Search by name y" },
    { "page.js": "Search by name" },
    MARKERS,
  );

  assert.deepEqual(found.leaks, [{ file: "a.js", marker: "Search by name" }]);
  assert.equal(isolationVerdict(found).ok, false);
});

test("a marker the lazy chunk lost is unseen, not a pass", () => {
  const found = isolationOf({ "a.js": "clean" }, { "page.js": "renamed" }, MARKERS);

  assert.deepEqual(found.unseen, MARKERS);
  assert.equal(isolationVerdict(found).ok, false);
});

test("clean first-load files and a chunk that carries the markers pass", () => {
  const found = isolationOf({ "a.js": "clean" }, { "page.js": "Search by name" }, MARKERS);

  assert.deepEqual(isolationVerdict(found), { ok: true, said: "" });
});

test("the gate says the leak when it fails and the target when it passes, in either kind", () => {
  const leak = isolationOf({ "a.js": "Search by name" }, { "page.js": "Search by name" }, MARKERS);
  const clean = isolationOf({ "a.js": "clean" }, { "page.js": "Search by name" }, MARKERS);
  const failed = isolationGate("S54", "page out of first load", "clean", leak);
  const passed = isolationGate("S18", "page out of first load", "clean", clean, "server-once");

  assert.deepEqual(
    [failed.kind, failed.pass, failed.value, failed.measured],
    ["check", false, 0, `"Search by name" in a.js`],
  );
  assert.deepEqual(
    [passed.kind, passed.pass, passed.value, passed.measured],
    ["server-once", true, 1, "clean"],
  );
});
