import assert from "node:assert/strict";
import { test } from "node:test";

import { splitByRecency } from "./model-recency.ts";

type Item = { label: string; current: boolean; star: { pressed: boolean } | null };

function item(label: string, options: { current?: boolean; starred?: boolean } = {}): Item {
  return {
    label,
    current: options.current === true,
    star: options.starred === true ? { pressed: true } : null,
  };
}

function labels(items: Item[]): string[] {
  return items.map((each) => each.label);
}

const CLAUDE = [
  "Default (Opus 5.5)",
  "Opus 5.5",
  "Fable 5.1",
  "Sonnet 5.5",
  "Haiku 5.5",
  "Haiku 4.5",
  "Sonnet 5",
  "Opus 5",
  "Fable 5",
  "Opus 4.8",
  "Opus 4.7",
];

test("the newest of each Claude family is current, the rest older", () => {
  const { current, older } = splitByRecency(CLAUDE.map((label) => item(label)));

  assert.deepEqual(labels(current), CLAUDE.slice(0, 5));
  assert.deepEqual(labels(older), CLAUDE.slice(5));
});

test("the selected older model stays current", () => {
  const rows = CLAUDE.map((label) => item(label, { current: label === "Opus 4.7" }));
  const { current, older } = splitByRecency(rows);

  assert.ok(labels(current).includes("Opus 4.7"));
  assert.equal(older.length, 5);
});

test("a starred older model stays current", () => {
  const rows = CLAUDE.map((label) => item(label, { starred: label === "Haiku 4.5" }));

  assert.ok(labels(splitByRecency(rows).current).includes("Haiku 4.5"));
});

test("codex-style names compare by version inside one family", () => {
  const rows = ["GPT-5.5 Codex", "GPT-5.4 Codex", "GPT-5.4 Codex Mini", "GPT-5.5"].map((label) =>
    item(label),
  );
  const { current, older } = splitByRecency(rows);

  assert.deepEqual(labels(current), ["GPT-5.5 Codex", "GPT-5.4 Codex Mini", "GPT-5.5"]);
  assert.deepEqual(labels(older), ["GPT-5.4 Codex"]);
});

test("names without a version are current", () => {
  const rows = ["Auto", "Opus, 1M context", "Opus 5.5", "Opus 4.7"].map((label) => item(label));

  assert.deepEqual(labels(splitByRecency(rows).older), ["Opus 4.7"]);
});

test("equal top versions in a family stay current together", () => {
  const rows = ["Opus 5.5", "Opus 5.5", "Opus 5"].map((label) => item(label));

  assert.equal(splitByRecency(rows).current.length, 2);
});
