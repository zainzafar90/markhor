import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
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
    is_error: null,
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

  assert.equal(summarizeTools(blocks), "Edited 1 file · made 1 edit");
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

  assert.equal(watched.snapshot(), "Ran 2 commands");
  reads = 0;
  Array.from({ length: 100 }, (_, index) => blocks.upsert([text("0", 9, "x".repeat(index))]));
  assert.equal(watched.snapshot(), "Ran 2 commands");
  assert.equal(reads, 0);

  blocks.upsert([tool("2", "Read", "")]);
  assert.equal(watched.snapshot(), "Ran 1 command · read 1 file");
  assert.equal(source.snapshot(), "Ran 1 command · read 1 file");
  stop();
});
