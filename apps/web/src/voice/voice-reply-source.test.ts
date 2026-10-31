import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { replyBlocks } from "./voice-reply-source.ts";

const RUN = "00000000-0000-7000-8000-000000000001";
const OTHER = "00000000-0000-7000-8000-000000000002";

function assistant(id: string, ordinal: number, text: string, run: string = RUN): Block {
  return { block_id: id, ordinal, command_id: null, run_id: run, kind: "assistant_text", text };
}

function index(blocks: Block[]) {
  const blockIndex = createBlockIndex();

  blockIndex.upsert(blocks);

  return blockIndex;
}

test("a reply is the run's assistant text in the order it was written", () => {
  const found = replyBlocks(index([assistant("b2", 2, "two"), assistant("b1", 1, "one")]), RUN);

  assert.deepEqual(
    found.map((block) => block.text),
    ["one", "two"],
  );
});

test("thinking and tool output of the run are never read", () => {
  const blocks: Block[] = [
    assistant("b1", 1, "said"),
    { block_id: "r", ordinal: 2, command_id: null, run_id: RUN, kind: "reasoning", text: "hmm" },
    {
      block_id: "t",
      ordinal: 3,
      command_id: null,
      run_id: RUN,
      kind: "tool",
      tool_id: "x",
      name: "Bash",
      input_preview: "ls",
      input_blob_id: null,
      is_error: false,
      output_preview: "SECRET OUTPUT",
      blob_id: null,
    },
  ];

  assert.deepEqual(
    replyBlocks(index(blocks), RUN).map((block) => block.text),
    ["said"],
  );
});

test("another run's text and a rewound block are left out", () => {
  const rewound: Block = { ...assistant("b3", 3, "folded"), rewound: OTHER };
  const found = replyBlocks(
    index([assistant("b1", 1, "mine"), assistant("b2", 2, "theirs", OTHER), rewound]),
    RUN,
  );

  assert.deepEqual(
    found.map((block) => block.text),
    ["mine"],
  );
});

test("a run with no assistant text gives an empty list", () => {
  assert.deepEqual(replyBlocks(index([]), RUN), []);
});
