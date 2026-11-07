import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnFold, TurnFolds } from "../fold/turn-fold.ts";
import { withTurnRevealed, withTurnToggled } from "../fold/use-open-turns.ts";
import { groupSlots } from "../tool/tool-groups.ts";
import { rowIndexOf, transcriptRows, type OpenGroups } from "./transcript-rows.ts";

const NONE: OpenGroups = new Map();

const ORDER = ["cmd:a", "txt:r:0", "tool:r:1", "tool:r:2", "txt:r:3", "run:r"];

const FOLD: TurnFold = {
  runId: "r",
  ids: ["txt:r:0", "tool:r:1", "tool:r:2"],
  statusId: "run:r",
};

const TURNS: TurnFolds = {
  work: new Map(FOLD.ids.map((id) => [id, FOLD])),
  ends: new Map([["run:r", FOLD]]),
};

function kinds(open: ReadonlySet<string>): string[] {
  return transcriptRows(ORDER, groupSlots(ORDER), NONE, undefined, TURNS, open).map(
    (row) => row.kind,
  );
}

test("a closed turn is one row between the question and the answer", () => {
  assert.deepEqual(kinds(new Set()), ["block", "turn", "block", "turn_end"]);
});

test("an open turn lists its work with the usual groups", () => {
  assert.deepEqual(kinds(new Set(["r"])), ["block", "turn", "block", "group", "block", "turn_end"]);
});

test("a block hidden in a closed turn points at the turn row", () => {
  const rows = transcriptRows(ORDER, groupSlots(ORDER), NONE, undefined, TURNS, new Set());

  assert.equal(rowIndexOf(rows, "tool:r:2"), 1);
  assert.equal(rows[1]?.key, "turn:txt:r:0");
});

test("revealing a hidden block opens its turn once", () => {
  const opened = withTurnRevealed(new Set(), TURNS, "tool:r:2");

  assert.deepEqual([...opened], ["r"]);
  assert.equal(withTurnRevealed(opened, TURNS, "tool:r:2"), opened);
  assert.equal(withTurnRevealed(new Set(), TURNS, "txt:r:3").size, 0);
});

test("toggling flips a turn", () => {
  const opened = withTurnToggled(new Set(), "r");

  assert.equal(opened.has("r"), true);
  assert.equal(withTurnToggled(opened, "r").has("r"), false);
});

test("a later run's tools stay visible when the earlier run folds", () => {
  const order = ["cmd:a", "tool:A:1", "tool:A:2", "tool:B:1", "tool:B:2", "run:A"];
  const fold: TurnFold = { runId: "A", ids: ["tool:A:1", "tool:A:2"], statusId: "run:A" };
  const turns: TurnFolds = {
    work: new Map(fold.ids.map((id) => [id, fold])),
    ends: new Map([["run:A", fold]]),
  };
  const slots = groupSlots(
    order,
    () => false,
    (id) => `${id.split(":")[1]}|${turns.work.get(id)?.runId ?? ""}`,
  );
  const rows = transcriptRows(order, slots, NONE, undefined, turns, new Set());

  assert.deepEqual(
    rows.map((row) => row.key),
    ["cmd:a", "turn:tool:A:1", "fold:tool:B:1", "run:A"],
  );
});

test("200 tools in a closed turn are three rows, so none of them mount", () => {
  const tools = Array.from({ length: 200 }, (_, index) => `tool:r:${index}`);
  const order = ["cmd:a", ...tools, "txt:r:final", "run:r"];
  const fold: TurnFold = { runId: "r", ids: tools, statusId: "run:r" };
  const turns: TurnFolds = {
    work: new Map(tools.map((id) => [id, fold])),
    ends: new Map([["run:r", fold]]),
  };
  const rows = transcriptRows(order, groupSlots(order), NONE, undefined, turns, new Set());

  assert.deepEqual(
    rows.map((row) => row.kind),
    ["block", "turn", "block", "turn_end"],
  );
});
