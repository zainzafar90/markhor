import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { newestAssistantText, previewText } from "./chat-group-reply-preview.ts";

function assistant(id: string, text: string): Block {
  return { block_id: id, ordinal: 1, command_id: null, run_id: null, kind: "assistant_text", text };
}

function user(id: string): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "user_text",
    text: "go",
    status: "completed",
    recovery: null,
  };
}

function index(blocks: Block[]) {
  return {
    order: () => blocks.map((block) => block.block_id),
    get: (id: string) => blocks.find((block) => block.block_id === id),
  };
}

test("the newest assistant text is the last reply, even with a user block after it", () => {
  const blocks = [assistant("a", "first"), assistant("b", "second"), user("u")];

  assert.equal(newestAssistantText(index(blocks)), "second");
});

test("a chat with no assistant text has no reply yet", () => {
  assert.equal(newestAssistantText(index([user("u")])), null);
});

test("a short reply is shown whole", () => {
  assert.deepEqual(previewText("short", 100), { text: "short", cut: false });
});

test("a long reply is cut at a paragraph end, so the preview does not stop mid-sentence", () => {
  const text = `${"a".repeat(60)}\n\n${"b".repeat(60)}`;
  const preview = previewText(text, 100);

  assert.equal(preview.cut, true);
  assert.equal(preview.text, "a".repeat(60));
});

test("a long reply with no paragraph break is cut at the limit", () => {
  const preview = previewText("x".repeat(500), 100);

  assert.equal(preview.cut, true);
  assert.equal(preview.text.length, 100);
});

test("a 20k-token reply previews in a bounded size, so painting four stays fast", () => {
  const preview = previewText("word ".repeat(80_000), 4_000);

  assert.ok(preview.text.length <= 4_000);
});
