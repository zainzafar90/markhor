import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";

const FIXTURE = new URL(
  "../../../../../crates/contract/fixtures/event-run-reconciled.json",
  import.meta.url,
);

function fixture(): Record<string, unknown> {
  return JSON.parse(readFileSync(FIXTURE, "utf8"));
}

test("run.reconciled reads its outcome and evidence", () => {
  const event = readEvent(fixture());

  assert.ok(event.type === "run.reconciled");
  assert.deepEqual(event.data, {
    outcome: "not_started",
    evidence: "the prompt is not in Claude's session history",
  });
});

test("run.reconciled rejects an outcome outside the contract", () => {
  const value = fixture();

  for (const outcome of ["maybe", "dispatch_unknown", null]) {
    const data = { outcome, evidence: "x" };
    assert.equal(parseWith(readEvent, { ...value, data }).ok, false, String(outcome));
  }

  assert.equal(parseWith(readEvent, { ...value, data: { outcome: "unknown" } }).ok, false);
  assert.equal(
    parseWith(readEvent, { ...value, data: { outcome: "unknown", evidence: 3 } }).ok,
    false,
  );
});
