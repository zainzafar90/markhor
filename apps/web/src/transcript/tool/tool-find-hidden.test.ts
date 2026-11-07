import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { findWords, phrasePattern } from "../../find/find-match.ts";
import { hiddenFindHit, plainShowsOutput } from "./tool-find-hidden.ts";

const EDIT: Block = {
  block_id: "tool:r:1",
  ordinal: 1,
  command_id: null,
  run_id: "r",
  kind: "tool",
  tool_id: "t",
  name: "Edit",
  input_preview: '{"file_path":"/a/b.ts","new_string":"needle here"}',
  input_blob_id: null,
  is_error: false,
  output_preview: "",
  blob_id: null,
};

const pattern = phrasePattern(findWords("needle"));

test("a hit in text the rich detail leaves out asks for the plain detail", () => {
  assert.equal(hiddenFindHit(EDIT, "/a/b.ts\n", pattern), true);
});

test("a hit the rich detail already draws, or no query, needs nothing", () => {
  assert.equal(hiddenFindHit(EDIT, "needle\n", pattern), false);
  assert.equal(hiddenFindHit(EDIT, "/a/b.ts\n", null), false);
  assert.equal(hiddenFindHit(EDIT, "/a/b.ts\n", phrasePattern(findWords("zzz"))), false);
});

test("plain detail leaves out output the rich detail already drew", () => {
  assert.equal(plainShowsOutput("out", true), false);
  assert.equal(plainShowsOutput("out", false), true);
  assert.equal(plainShowsOutput(null, false), false);
});
