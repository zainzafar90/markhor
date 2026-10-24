import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/block-contract.ts";
import type { CommandStatus } from "../contract/command-contract.ts";
import { createBlockIndex } from "./transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import type { ZenroEvent } from "../contract/event-contract.ts";

function user(id: string, ordinal: number, status: CommandStatus): Block {
  return {
    block_id: `cmd:${id}`,
    ordinal,
    command_id: id,
    run_id: null,
    kind: "user_text",
    text: id,
    status,
    recovery: null,
  };
}

function reply(id: string, ordinal: number): Block {
  return {
    block_id: `txt:${id}`,
    ordinal,
    command_id: null,
    run_id: "r",
    kind: "assistant_text",
    text: id,
  };
}

function started(commandId: string): ZenroEvent {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 10,
    conversation_id: "c",
    run_id: "r2",
    command_id: commandId,
    at: "2026-10-24T00:00:00Z",
    type: "run.started",
    data: { native_session_id: "s", model: "m" },
  };
}

test("queued messages stay below newer replies", () => {
  const index = createBlockIndex();

  index.replaceAll([user("a", 1, "running"), user("b", 2, "queued")]);
  index.upsert([reply("a", 3)]);

  assert.deepEqual(index.order(), ["cmd:a", "txt:a", "cmd:b"]);
});

test("a started message moves after the previous reply", () => {
  const index = createBlockIndex();

  index.replaceAll([user("a", 1, "completed"), user("b", 2, "queued"), reply("a", 3)]);

  const moved = foldEvent(started("b"), { get: index.get, nextOrdinal: index.nextOrdinal });

  index.upsert(moved);

  const block = index.get("cmd:b");

  assert.ok(block?.kind === "user_text");
  assert.equal(block.status, "running");
  assert.equal(block.ordinal, 4);
  assert.deepEqual(index.order(), ["cmd:a", "txt:a", "cmd:b"]);

  index.upsert([reply("b", 5)]);
  assert.deepEqual(index.order(), ["cmd:a", "txt:a", "cmd:b", "txt:b"]);
});
