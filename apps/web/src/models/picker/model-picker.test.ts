import assert from "node:assert/strict";
import { test } from "node:test";

import { keyedIndex } from "./model-picker-keys.ts";
import { matchScore, rankBy } from "./model-picker-search.ts";
import { pickerView, startKey, unlistedIdRow, type PickerRow } from "./model-picker-sections.ts";

function row(id: string, label: string, options: { starred?: boolean; current?: boolean } = {}) {
  const star = { label: "star", pressed: options.starred === true, run: () => undefined };

  return {
    id,
    label,
    hint: null,
    current: options.current === true,
    star: id === "default" ? null : star,
    pick: () => undefined,
  } satisfies PickerRow;
}

const ROWS = [
  row("default", "Default"),
  row("fable", "Fable"),
  row("opus", "Opus 5.5", { starred: true }),
  row("opus[1m]", "Opus, 1M context", { current: true }),
  row("sonnet", "Sonnet"),
];

test("search needs every word to hit the label or the id", () => {
  assert.equal(matchScore("opus 1m", "Opus, 1M context", "opus[1m]"), 3);
  assert.equal(matchScore("opus haiku", "Opus 5.5", "opus"), null);
  assert.equal(matchScore("SONN", "Sonnet", "sonnet"), 1);
});

test("exact and prefix hits rank above loose ones", () => {
  const ranked = rankBy([row("a", "Big opus"), row("opus", "Other"), row("b", "Opus two")], "opus");

  assert.deepEqual(
    ranked.map((each) => each.id),
    ["opus", "b", "a"],
  );
});

test("an empty query keeps the order and equal scores stay stable", () => {
  assert.deepEqual(
    rankBy(ROWS, "  ").map((each) => each.id),
    ROWS.map((each) => each.id),
  );
  assert.deepEqual(
    rankBy(ROWS, "o").map((each) => each.id),
    ["opus", "opus[1m]", "sonnet"],
  );
});

test("favourites lead and default leads its own section", () => {
  const view = pickerView(ROWS, "Claude", "");

  assert.deepEqual(
    view.sections.map((each) => each.label),
    ["Favourites", "Claude"],
  );
  assert.equal(view.sections[0]?.entries[0]?.row.id, "opus");
  assert.equal(view.sections[1]?.entries[0]?.row.id, "default");
});

test("no favourites means one section named for the agent", () => {
  const view = pickerView([row("default", "Default"), row("a", "A")], "Codex", "");

  assert.deepEqual(
    view.sections.map((each) => each.label),
    ["Codex"],
  );
});

test("a section with no match disappears", () => {
  const view = pickerView(ROWS, "Claude", "sonnet");

  assert.deepEqual(
    view.sections.map((each) => each.label),
    ["Claude"],
  );
  assert.equal(view.flat.length, 1);
});

test("an unlisted valid id adds a Use row, last", () => {
  const view = pickerView(ROWS, "Claude", "gpt-9");

  assert.equal(view.flat.length, 1);
  assert.deepEqual(view.flat[0]?.kind === "use" && view.flat[0].use, {
    id: "gpt-9",
    problem: null,
  });
  assert.equal(pickerView(ROWS, "Claude", "opus").flat.at(-1)?.kind, "row");
});

test("a listed id never repeats as a Use row", () => {
  assert.equal(unlistedIdRow("fable", ROWS, 1), null);
  assert.equal(unlistedIdRow("   ", ROWS, 0), null);
});

test("an invalid id shows its problem only when nothing else matched", () => {
  assert.equal(unlistedIdRow("-bad", ROWS, 0)?.problem, "A model id can't start with -.");
  assert.equal(unlistedIdRow("opus 5", ROWS, 1), null);
  assert.equal(unlistedIdRow("a b", ROWS, 0)?.problem !== null, true);
});

test("the start row is the current model, or the best match when typing", () => {
  assert.equal(startKey(pickerView(ROWS, "Claude", "").flat, ""), "row:opus[1m]");
  assert.equal(startKey(pickerView(ROWS, "Claude", "so").flat, "so"), "row:sonnet");
  assert.equal(startKey([], ""), null);
});

test("arrows wrap and pages clamp", () => {
  assert.equal(keyedIndex("ArrowDown", 4, 5), 0);
  assert.equal(keyedIndex("ArrowUp", 0, 5), 4);
  assert.equal(keyedIndex("PageDown", 2, 5), 4);
  assert.equal(keyedIndex("PageUp", 2, 5), 0);
  assert.equal(keyedIndex("a", 0, 5), null);
  assert.equal(keyedIndex("ArrowDown", 0, 0), null);
});

test("filtering stays instant at 500 models", () => {
  const many = Array.from({ length: 500 }, (_, index) => row(`m-${index}`, `Model ${index}`));
  const started = performance.now();

  for (let pass = 0; pass < 20; pass += 1) {
    pickerView(many, "Agent", "model 4");
  }

  assert.ok((performance.now() - started) / 20 < 10);
});

const CLAUDE_ROWS = [
  row("default", "Default (Opus 5.5)"),
  row("opus", "Opus 5.5"),
  row("opus47", "Opus 4.7"),
  row("opus48", "Opus 4.8"),
];

test("older models sit behind one toggle row, opened on demand", () => {
  const closed = pickerView(CLAUDE_ROWS, "Claude", "");

  assert.deepEqual(
    closed.flat.map((entry) => entry.key),
    ["row:default", "row:opus", "older-toggle"],
  );

  const open = pickerView(CLAUDE_ROWS, "Claude", "", [], true);

  assert.deepEqual(
    open.flat.map((entry) => entry.key),
    ["row:default", "row:opus", "older-toggle", "row:opus47", "row:opus48"],
  );
});

test("typing ignores the split and lists every match flat", () => {
  const view = pickerView(CLAUDE_ROWS, "Claude", "opus");

  assert.equal(
    view.flat.some((entry) => entry.kind === "older"),
    false,
  );
  assert.equal(view.flat.length, 4);
});

test("starring the newest model keeps older versions folded", () => {
  const starred = [
    row("default", "Default (Opus 5.5)"),
    row("opus", "Opus 5.5", { starred: true }),
    row("opus47", "Opus 4.7"),
  ];
  const keys = pickerView(starred, "Claude", "").flat.map((entry) => entry.key);

  assert.deepEqual(keys, ["row:opus", "row:default", "older-toggle"]);
});
