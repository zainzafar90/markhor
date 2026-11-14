import assert from "node:assert/strict";
import { test } from "node:test";

import { replyCommandId } from "./next-step-command-id.ts";

const BLOCK = "01920000-0000-7000-8000-00000000b001";
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-8[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

function blockId(n: number): string {
  return `01920000-0000-7000-8000-${n.toString(16).padStart(12, "0")}`;
}

test("the id is a valid v8-shaped uuid", () => {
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

test("thousands of blocks and buttons never share an id", () => {
  const ids = new Set<string>();

  for (let block = 0; block < 5000; block += 1) {
    ids.add(replyCommandId(blockId(block), 0));
    ids.add(replyCommandId(blockId(block), 1));
  }

  assert.equal(ids.size, 10_000);
});

test("two blocks the old 32-bit hash gave one id stay apart", () => {
  assert.notEqual(replyCommandId(blockId(0xc00aa), 0), replyCommandId(blockId(0x13f810), 0));
});

test("the id is built from a SHA-256 of namespace, index and block", async () => {
  const text = new TextEncoder().encode(`markhor-next-step-reply\u00000\u0000${BLOCK}`);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", text));
  const hex = Array.from(digest.slice(0, 16), (byte) => byte.toString(16).padStart(2, "0")).join(
    "",
  );
  const id = replyCommandId(BLOCK, 0).replaceAll("-", "");

  assert.equal(id.slice(0, 12), hex.slice(0, 12));
  assert.equal(id.slice(13, 16), hex.slice(13, 16));
  assert.equal(id.slice(17), hex.slice(17));
});
