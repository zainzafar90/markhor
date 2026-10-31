import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block, BlockPage } from "../contract/run/block-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { completeReplyBlocks } from "./voice-reply-pages.ts";

function assistant(ordinal: number, text: string): Block {
  return {
    block_id: `b${ordinal}`,
    ordinal,
    command_id: "command",
    run_id: "run",
    kind: "assistant_text",
    text,
  };
}

function page(blocks: Block[], next: number | null, generation = 1): BlockPage {
  return {
    environment_id: "env",
    seq: 10,
    journal_generation: generation,
    blocks,
    next_before: next,
  };
}

test("a reply spans all pages, including text before a steer and beyond the visible window", async () => {
  const pages = [
    page([assistant(6, "last")], 6),
    page(
      [
        {
          block_id: "steer",
          ordinal: 4,
          command_id: "steer-command",
          run_id: "run",
          kind: "user_text",
          text: "also",
          status: "completed",
          recovery: null,
        },
        assistant(5, "middle"),
      ],
      4,
    ),
    page(
      [
        {
          block_id: "prompt",
          ordinal: 1,
          command_id: "command",
          run_id: "run",
          kind: "user_text",
          text: "do it",
          status: "completed",
          recovery: null,
        },
        assistant(2, "first"),
      ],
      1,
    ),
  ];
  const cursors: (number | null)[] = [];
  const reply = await completeReplyBlocks(
    {
      getBlocks: async (_chat, before) => {
        cursors.push(before);
        const value = pages.shift();

        assert.ok(value);

        return { kind: "ok", status: 200, value };
      },
      onUnauthorized() {},
    },
    "chat",
    "run",
  );

  assert.deepEqual(
    reply.map((block) => block.text),
    ["first", "middle", "last"],
  );
  assert.deepEqual(cursors, [null, 6, 4]);
});

test("a failed older page refuses to speak a truncated reply", async () => {
  let calls = 0;

  await assert.rejects(
    completeReplyBlocks(
      {
        getBlocks: async () => {
          calls += 1;

          return calls === 1
            ? { kind: "ok", status: 200, value: page([assistant(6, "last")], 6) }
            : { kind: "unknown", reason: "offline" };
        },
        onUnauthorized() {},
      },
      "chat",
      "run",
    ),
    /No reply from this server/,
  );
});

test("a rewind between pages refuses to combine two journal generations", async () => {
  let calls = 0;

  await assert.rejects(
    completeReplyBlocks(
      {
        getBlocks: async () => {
          calls += 1;

          return { kind: "ok", status: 200, value: page([assistant(calls, "text")], calls, calls) };
        },
        onUnauthorized() {},
      },
      "chat",
      "run",
    ),
    /changed while loading/,
  );
});

test("a fully loaded finished reply remains readable offline without a fetch", async () => {
  const blocks = createBlockIndex();

  blocks.upsert([
    {
      block_id: "prompt",
      ordinal: 1,
      command_id: "command",
      run_id: "run",
      kind: "user_text",
      text: "go",
      status: "completed",
      recovery: null,
    },
    assistant(2, "cached"),
    {
      block_id: "end",
      ordinal: 3,
      command_id: "command",
      run_id: "run",
      kind: "run_status",
      status: "completed",
      error: null,
    },
  ]);

  const reply = await completeReplyBlocks(
    {
      getBlocks: () => assert.fail("a complete cached reply needs no network"),
      onUnauthorized() {},
    },
    "chat",
    "run",
    blocks,
  );

  assert.deepEqual(
    reply.map((block) => block.text),
    ["cached"],
  );
});
