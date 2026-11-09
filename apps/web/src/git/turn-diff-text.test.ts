import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import { changedText, chatLabel, headMovedText, turnRowText } from "./turn-diff-text.ts";

function turn(over: Partial<TurnSummary>): TurnSummary {
  return {
    run_id: "01920000-0000-7000-8000-00000000a001",
    number: 1,
    prompt: "go",
    state: "ready",
    reason: null,
    start_saved: true,
    files: 3,
    added: 40,
    deleted: 12,
    skipped: 0,
    head_moved: null,
    ...over,
  };
}

test("a turn that changed three files ends with the totals", () => {
  assert.equal(turnRowText(turn({})), "Changed 3 files +40 −12");
  assert.equal(changedText(turn({ files: 1, added: 1, deleted: 0 })), "Changed 1 file +1 −0");
});

test("a turn with no changes has no row", () => {
  assert.equal(turnRowText(turn({ files: 0, added: 0, deleted: 0 })), null);
});

test("a running turn has no row until it ends", () => {
  assert.equal(turnRowText(turn({ state: "running" })), null);
});

test("a dropped checkpoint keeps its totals and says it is no longer kept", () => {
  assert.equal(turnRowText(turn({ state: "dropped" })), "Changed 3 files +40 −12 · No longer kept");
  assert.equal(turnRowText(turn({ state: "dropped", files: 0 })), "No longer kept");
});

test("a turn that saved no start says why, except in a folder with no repository", () => {
  assert.equal(
    turnRowText(turn({ state: "not_saved", reason: "timed_out" })),
    "Changes not saved for this turn: saving took too long",
  );
  assert.equal(turnRowText(turn({ state: "not_saved", reason: "not_git" })), null);
});

test("this chat says whether it reads to now or stops at a turn's end, and why", () => {
  assert.match(chatLabel({ endsAt: null }), /up to now/);
  assert.match(chatLabel({ endsAt: null }), /running/);
  assert.match(chatLabel({ endsAt: 4 }), /end of turn 4/);
  assert.match(chatLabel({ endsAt: 4 }), /edits made since are in All changes/);
});

test("head moves show short hashes", () => {
  const from = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
  const to = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

  assert.equal(headMovedText({ from, to }), "HEAD moved 4b825dc → e69de29 during this turn");
});
