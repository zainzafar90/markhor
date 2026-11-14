import assert from "node:assert/strict";
import { test } from "node:test";

import { replyCommandId } from "./next-step-command-id.ts";

const BLOCK = "01920000-0000-7000-8000-00000000b001";
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

test("the id is a valid v7-shaped uuid", () => {
  assert.match(replyCommandId(BLOCK, 0), UUID);
  assert.match(replyCommandId(BLOCK, 1), UUID);
});

test("the same block and button always give the same id, so a double tap sends once", () => {
  assert.equal(replyCommandId(BLOCK, 0), replyCommandId(BLOCK, 0));
});

test("another button or another block gives another id", () => {
  const other = "01920000-0000-7000-8000-00000000b002";

  assert.notEqual(replyCommandId(BLOCK, 0), replyCommandId(BLOCK, 1));
  assert.notEqual(replyCommandId(BLOCK, 0), replyCommandId(other, 0));
});
