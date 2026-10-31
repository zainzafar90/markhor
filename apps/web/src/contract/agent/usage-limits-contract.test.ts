import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";
import { readModelsReply } from "./model-list-contract.ts";
import { readUsageSummaryReply } from "./usage-summary-contract.ts";

const FIXTURE_DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function loadObject(file: string): Record<string, unknown> {
  const value: unknown = JSON.parse(readFileSync(new URL(file, FIXTURE_DIR), "utf8"));
  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return { ...value };
}

test("limits events have no conversation and fractions stay within 0..1", () => {
  const fixture = loadObject("event-usage-limits-observed.json");
  const event = readEvent(fixture);
  const data = fixture["data"];
  assert.ok(typeof data === "object" && data !== null && "windows" in data);

  assert.equal(event.conversation_id, null);
  assert.equal(event.type, "usage.limits_observed");

  const over = { ...data, windows: [{ id: "w", label: "w", used_fraction: 1.5, resets_at: null }] };
  assert.equal(parseWith(readEvent, { ...fixture, data: over }).ok, false);
});

test("model and summary readers reject values outside the contract", () => {
  const models = loadObject("reply-models.json");
  const summary = loadObject("reply-usage-summary.json");
  const agents = models["agents"];
  assert.ok(Array.isArray(agents));

  const guessed = { ...agents[0], source: "guess" };
  assert.equal(parseWith(readModelsReply, { ...models, agents: [guessed] }).ok, false);
  assert.equal(parseWith(readUsageSummaryReply, { ...summary, range: "year" }).ok, false);
});
