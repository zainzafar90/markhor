import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";

const FIXTURE = new URL(
  "../../../../../crates/contract/fixtures/event-checkpoint-captured.json",
  import.meta.url,
);

function loadFixture(): Record<string, unknown> & { data: Record<string, unknown> } {
  return JSON.parse(readFileSync(FIXTURE, "utf8"));
}

test("checkpoint events read their facts and reject unknown values", () => {
  const fixture = loadFixture();

  const event = readEvent(fixture);
  assert.equal(event.type, "checkpoint.captured");
  assert.equal(event.type === "checkpoint.captured" ? event.data.reason : null, "too_big");
  assert.equal(
    parseWith(readEvent, { ...fixture, data: { ...fixture["data"], status: "gone" } }).ok,
    false,
  );
  assert.equal(
    parseWith(readEvent, { ...fixture, data: { ...fixture["data"], reason: "slow" } }).ok,
    false,
  );
});
