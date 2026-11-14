import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { ToolKind } from "../../contract/run/tool-facts-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { summarizeTools } from "./tool-summary.ts";
import { summarySource } from "./tool-summary-source.ts";

function tool(id: string, name: string, input: string): Block {
  return {
    block_id: `tool:r:${id}`,
    ordinal: 1,
    command_id: null,
    run_id: "r",
    kind: "tool",
    tool_id: id,
    name,
    input_preview: input,
    input_blob_id: null,
    is_error: false,
    output_preview: null,
    blob_id: null,
  };
}

function text(id: string, ordinal: number, body: string): Block {
  return {
    block_id: `txt:r:${id}`,
    ordinal,
    command_id: null,
    run_id: "r",
    kind: "assistant_text",
    text: body,
  };
}

const PATCH_A = JSON.stringify({ input: "*** Begin Patch\n*** Update File: a.ts\n@@\n-x\n+y" });

test("one Codex fileChange touching two files counts both, since each path was edited", () => {
  const change = JSON.stringify({ changes: [{ path: "/w/a.rs" }, { path: "/w/b.rs" }] });

  assert.equal(summarizeTools([tool("1", "fileChange", change)]), "Edited 2 files");
});

test("two patches to the same file count one file, since paths are deduplicated", () => {
  const blocks = [tool("1", "apply_patch", PATCH_A), tool("2", "apply_patch", PATCH_A)];

  assert.equal(summarizeTools(blocks), "Edited 1 file");
});

test("an edit without a readable path counts as an edit, not an invented file", () => {
  const blocks = [tool("1", "Edit", '{"file_path":"a.ts"}'), tool("2", "apply_patch", "{}")];

  assert.equal(summarizeTools(blocks), "Edited 1 file, made 1 edit");
});

test("an edit still waiting for its result reads as editing, not edited", () => {
  const waiting = { ...tool("1", "Edit", '{"file_path":"a.ts"}'), is_error: null };
  const done = tool("2", "Edit", '{"file_path":"b.ts"}');

  assert.equal(summarizeTools([waiting]), "Editing 1 file");
  assert.equal(summarizeTools([waiting, done]), "Editing 2 files");
  assert.equal(summarizeTools([done]), "Edited 1 file");
});

test("every agent's to-do tool reads as a todo update, never as a file write", () => {
  const blocks = ["update_plan", "TodoWrite", "todowrite", "TaskCreate"].map((name, index) =>
    tool(String(index), name, "{}"),
  );

  assert.equal(summarizeTools(blocks), "Updated todos");
});

test("a group summary ignores unrelated streaming text, so chunks never reread members", () => {
  const blocks = createBlockIndex();
  const members = ["tool:r:1", "tool:r:2"];

  blocks.upsert([tool("1", "Bash", ""), tool("2", "Bash", "")]);

  const source = summarySource(blocks, members);
  let reads = 0;
  const counted = {
    subscribeBlock: blocks.subscribeBlock,
    get(id: string): Block | undefined {
      reads += 1;
      return blocks.get(id);
    },
  };
  const watched = summarySource(counted, members);
  const stop = watched.subscribe(() => undefined);

  assert.equal(watched.snapshot().text, "Ran 2 commands");
  reads = 0;
  Array.from({ length: 100 }, (_, index) => blocks.upsert([text("0", 9, "x".repeat(index))]));
  assert.equal(watched.snapshot().text, "Ran 2 commands");
  assert.equal(reads, 0);

  blocks.upsert([tool("2", "Read", "")]);
  assert.equal(watched.snapshot().text, "Ran 1 command, read 1 file");
  assert.equal(source.snapshot().text, "Ran 1 command, read 1 file");
  stop();
});

function withFacts(block: Block, kind: ToolKind, target: string | null = null): Block {
  return block.kind === "tool"
    ? { ...block, facts: { kind, target, added: null, removed: null } }
    : block;
}

test("facts name the kind when the tool name is unknown", () => {
  const blocks = [withFacts(tool("1", "mystery", "{}"), "command")];

  assert.equal(summarizeTools(blocks), "Ran 1 command");
});

test("a cut input still counts its file through the facts target", () => {
  const blocks = [withFacts(tool("1", "Write", '{"content":"x'), "edit", "/w/a.ts")];

  assert.equal(summarizeTools(blocks), "Edited 1 file");
});

test("every kind present is named, failures last", () => {
  const blocks = [
    tool("1", "Bash", ""),
    tool("2", "Bash", ""),
    tool("3", "Bash", ""),
    tool("4", "Edit", '{"file_path":"a.ts"}'),
    tool("5", "Edit", '{"file_path":"b.ts"}'),
    tool("6", "Read", ""),
    { ...tool("7", "Grep", ""), is_error: true },
  ];

  assert.equal(
    summarizeTools(blocks),
    "Ran 3 commands, edited 2 files, read 1 file, searched 1 time, 1 failed",
  );
});

test("agents count as agents", () => {
  const blocks = [withFacts(tool("1", "Task", "{}"), "agent", "review")];

  assert.equal(summarizeTools(blocks), "Started 1 agent");
});
