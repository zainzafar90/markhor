import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import type { RewindPreview } from "../contract/transfer/rewind-contract.ts";
import { canForkFrom, canRewindTo, rewindChoices } from "./rewind-choices.ts";

function preview(patch: Partial<RewindPreview> = {}): RewindPreview {
  return {
    environment_id: "e",
    run_id: "r",
    ordinal: 3,
    turns: 2,
    chat: { state: "available" },
    files: {
      state: "available",
      files: [
        { path: "a.txt", identity: "a", action: "write", state: "clean" },
        { path: "b.txt", identity: "b", action: "delete", state: "changed_since" },
        { path: "gone.txt", identity: "gone", action: "write", state: "unavailable" },
      ],
      skipped: [],
    },
    ...patch,
  };
}

function prompt(extra: Partial<Extract<Block, { kind: "user_text" }>> = {}): Block {
  return {
    block_id: "cmd:a",
    ordinal: 1,
    command_id: "a",
    run_id: null,
    kind: "user_text",
    text: "hello",
    status: "completed",
    recovery: null,
    ...extra,
  };
}

test("files that are still saved are ticked and lost ones never are", () => {
  const choices = rewindChoices(preview(), new Set());

  assert.deepEqual(choices.ticked, ["a.txt", "b.txt"]);
  assert.deepEqual(choices.chatAndFiles, { enabled: true });
  assert.equal(choices.filesOnly, null);
});

test("unticking every file turns the files choice off and says why", () => {
  const choices = rewindChoices(preview(), new Set(["a.txt", "b.txt"]));

  assert.deepEqual(choices.chatAndFiles, { enabled: false, reason: "No files are ticked" });
  assert.deepEqual(choices.chatOnly, { enabled: true });
});

test("a folder that is not a repository keeps chat only with the reason", () => {
  const reason = "This folder isn't a repository";
  const choices = rewindChoices(preview({ files: { state: "unavailable", reason } }), new Set());

  assert.deepEqual(choices.chatAndFiles, { enabled: false, reason });
  assert.deepEqual(choices.chatOnly, { enabled: true });
});

test("an agent that cannot cut turns the chat choices off and offers files only", () => {
  const reason = "pi cannot rewind a chat yet";
  const choices = rewindChoices(preview({ chat: { state: "unavailable", reason } }), new Set());

  assert.deepEqual(choices.chatOnly, { enabled: false, reason });
  assert.deepEqual(choices.chatAndFiles, { enabled: false, reason });
  assert.deepEqual(choices.filesOnly, { enabled: true });
});

test("turns that changed no files leave nothing to put back", () => {
  const choices = rewindChoices(
    preview({ files: { state: "available", files: [], skipped: [] } }),
    new Set(),
  );

  assert.deepEqual(choices.chatAndFiles, {
    enabled: false,
    reason: "No files changed in these turns",
  });
});

test("only a message that began a finished run is a rewind target", () => {
  assert.equal(canRewindTo(prompt()), true);
  assert.equal(canRewindTo(prompt({ status: "failed" })), true);
  assert.equal(canRewindTo(prompt({ status: "queued" })), false);
  assert.equal(canRewindTo(prompt({ status: "running" })), false);
  assert.equal(canRewindTo(prompt({ status: "delivered" })), false);
  assert.equal(canRewindTo(prompt({ command_id: null })), false);
  assert.equal(canRewindTo(prompt({ rewound: "r1" })), false);
});

test("an unknown native outcome can be rewound before but cannot be included in a fork", () => {
  const unknown = prompt({ status: "dispatch_unknown" });

  assert.equal(canRewindTo(unknown), true);
  assert.equal(canForkFrom(unknown), false);
  assert.equal(canForkFrom(prompt({ status: "failed" })), true);
});
