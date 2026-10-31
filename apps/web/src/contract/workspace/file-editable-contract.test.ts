import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readFileText } from "./folder-files-contract.ts";

const DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);
const MIB = 1024 * 1024;

function editable(): Record<string, unknown> {
  const value: unknown = JSON.parse(readFileSync(new URL("file-text-editable.json", DIR), "utf8"));

  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return Object.fromEntries(Object.entries(value));
}

function withExact(change: Record<string, unknown>): Record<string, unknown> {
  const base = editable();
  const exact: unknown = base["exact"];

  assert.ok(typeof exact === "object" && exact !== null);

  return { ...base, exact: { ...exact, ...change } };
}

test("an editable file that was cut short is refused", () => {
  assert.equal(parseWith(readFileText, { ...editable(), truncated: true }).ok, false);
});

test("an editable file with mixed line endings is refused", () => {
  assert.equal(parseWith(readFileText, withExact({ line_ending: "mixed" })).ok, false);
});

test("an editable file from a reference folder is refused", () => {
  assert.equal(parseWith(readFileText, { ...editable(), root_id: "ref-3f9c2a71" }).ok, false);
});

test("an editable file over the 1 MiB edit cap is refused", () => {
  assert.equal(parseWith(readFileText, { ...editable(), size: MIB + 1 }).ok, false);
});

test("an editable file exactly at the cap is accepted", () => {
  assert.equal(parseWith(readFileText, { ...editable(), size: MIB }).ok, true);
});

test("a read-only file may be cut short, mixed, large or from a reference folder", () => {
  const readOnly = { kind: "read_only", reason: "too_large" };
  const loose = { ...editable(), edit: readOnly, truncated: true, size: MIB + 1, root_id: "r" };

  assert.equal(parseWith(readFileText, loose).ok, true);
  assert.equal(
    parseWith(readFileText, { ...loose, exact: withExact({ line_ending: "mixed" })["exact"] }).ok,
    true,
  );
});
