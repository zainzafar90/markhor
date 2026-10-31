import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { CommandStatus } from "../../contract/run/command-contract.ts";
import { createRunTracker } from "../run/transcript-active-run.ts";
import { createBlockIndex } from "./transcript-blocks.ts";

function prompt(id: string, ordinal: number, status: CommandStatus): Block {
  return {
    block_id: id,
    ordinal,
    command_id: id,
    run_id: "run",
    kind: "user_text",
    text: id,
    status,
    recovery: null,
  };
}

test("streamed text and queued rows never make active-run readers walk the transcript", () => {
  const blocks = createBlockIndex();
  const runs = createRunTracker();
  const running = prompt("opening", 1, "running");

  blocks.upsert([running, prompt("queued", 3, "queued")]);
  runs.trackBlocks([running]);

  for (let ordinal = 4; ordinal < 104; ordinal += 1) {
    blocks.upsert([
      {
        block_id: "reply",
        ordinal,
        command_id: "opening",
        run_id: "run",
        kind: "assistant_text",
        text: "more",
      },
    ]);

    const indexed = {
      ...blocks,
      order: () => {
        throw new Error("transcript scan");
      },
    };

    for (let row = 0; row < 20; row += 1) {
      assert.equal(runs.activeRunId(indexed), "run");
      assert.equal(indexed.newestPrompt(), running);
    }
  }
});

test("prompt lookup follows lifecycle changes, history replacement and disposal", () => {
  const blocks = createBlockIndex();
  const first = prompt("first", 1, "running");
  const next = prompt("next", 4, "running");

  blocks.replaceAll([first, prompt("steer", 3, "steering")]);
  assert.equal(blocks.newestPrompt(), first);
  blocks.upsert([next]);
  assert.equal(blocks.newestPrompt(), next);
  blocks.upsert([{ ...next, kind: "notice", text: "gone" }]);
  assert.equal(blocks.newestPrompt(), first);
  blocks.replaceAll([prompt("queued", 7, "queued")]);
  blocks.prepend([first]);
  assert.equal(blocks.newestPrompt(), first);
  blocks.dispose();
  assert.equal(blocks.newestPrompt(), null);
});
