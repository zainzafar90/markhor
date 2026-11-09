import assert from "node:assert/strict";
import { test } from "node:test";

import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import { columnDiffText } from "./chat-group-diff-text.ts";

function turn(patch: Partial<TurnSummary>): TurnSummary {
  return {
    run_id: "01920000-0000-7000-8000-00000000b001",
    number: 1,
    prompt: "go",
    state: "ready",
    reason: null,
    start_saved: true,
    files: 3,
    added: 40,
    deleted: 7,
    skipped: 0,
    head_moved: null,
    ...patch,
  };
}

test("a finished turn shows its files and line counts", () => {
  assert.equal(columnDiffText([turn({})]), "Changed 3 files +40 −7");
});

test("a chat with no turns says nothing ran yet", () => {
  assert.equal(columnDiffText([]), "No turn yet");
});

test("a running turn says it is still working, not that nothing changed", () => {
  assert.equal(columnDiffText([turn({ state: "running" })]), "Still working");
});

test("a finished turn with no file changes says so", () => {
  assert.equal(columnDiffText([turn({ files: 0, added: 0, deleted: 0 })]), "No file changes");
});

test("a turn whose changes were not saved says why instead of reading as no changes", () => {
  const text = columnDiffText([turn({ state: "not_saved", reason: "too_big" })]);

  assert.match(text, /not saved/);
});

test("the newest turn speaks when there are several", () => {
  const text = columnDiffText([turn({ files: 1, added: 1, deleted: 0 }), turn({ number: 2 })]);

  assert.equal(text, "Changed 3 files +40 −7");
});
