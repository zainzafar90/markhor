import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readEvent } from "../../contract/run/event-contract.ts";
import {
  compactingLine,
  compactingSignal,
  nextCompacting,
  type Compacting,
  type CompactingSignal,
} from "./compacting-state.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, FIXTURES), "utf8"));
}

const manual: CompactingSignal = { kind: "started", trigger: "manual" };
const auto: CompactingSignal = { kind: "started", trigger: "auto" };
const cleared: CompactingSignal = { kind: "cleared" };

/* same vectors as mobile-core compacting tests */
const VECTORS: [string, CompactingSignal[], Compacting][] = [
  ["not compacting", [], null],
  ["manual", [manual], { trigger: "manual", since: 0 }],
  ["auto mid-turn", [auto], { trigger: "auto", since: 0 }],
  ["ended by boundary", [auto, cleared], null],
  ["ended by run end without a boundary", [manual, cleared], null],
  ["interrupted", [auto, cleared], null],
];

for (const [name, signals, expected] of VECTORS) {
  test(`compacting vector: ${name}`, () => {
    const state = signals.reduce<Compacting>(
      (prev, signal) => nextCompacting(prev, signal, 0),
      null,
    );

    assert.deepEqual(state, expected);
  });
}

test("a signal that is not about compaction keeps the state", () => {
  const state: Compacting = { trigger: "auto", since: 5 };

  assert.equal(nextCompacting(state, null, 9), state);
});

test("a started signal stamps the receipt time", () => {
  assert.deepEqual(nextCompacting(null, manual, 42), { trigger: "manual", since: 42 });
});

test("the line counts whole seconds and never goes negative", () => {
  assert.equal(compactingLine(12_900), "12s · compacting context…");
  assert.equal(compactingLine(-5), "0s · compacting context…");
});

test("run.compacting reads and maps to a started signal", () => {
  const event = readEvent(fixture("event-run-compacting.json"));

  assert.deepEqual(compactingSignal(event), manual);
});

test("run.compacted maps to cleared", () => {
  const event = readEvent(fixture("event-run-compacted.json"));

  assert.deepEqual(compactingSignal(event), cleared);
});
