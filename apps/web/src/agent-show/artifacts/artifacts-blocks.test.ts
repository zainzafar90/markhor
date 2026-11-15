import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { SHOW_FILE_TOOL } from "../show-tool-output.ts";
import { artifactListOf } from "./artifacts-changed-list.ts";
import { createArtifactBlocksSnapshot } from "./artifacts-blocks.ts";

function shown(id: string, path: string): Block {
  const files = [{ path, kind: "image", size: 1 }];

  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "tool",
    tool_id: id,
    name: SHOW_FILE_TOOL,
    input_preview: "{}",
    input_blob_id: null,
    is_error: false,
    output_preview: JSON.stringify({ files }),
    blob_id: null,
  };
}

function text(id: string): Block {
  return {
    block_id: id,
    ordinal: 2,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text: "hi",
  };
}

test("the blocks stay the same array until a card changes", () => {
  const all = new Map<string, Block>([["c", shown("c", "a.png")]]);
  const order = ["c"];
  const read = createArtifactBlocksSnapshot({ order: () => order, get: (id) => all.get(id) });
  const first = read();

  all.set("t", text("t"));
  order.push("t");
  assert.equal(read(), first);

  all.set("d", shown("d", "b.png"));
  order.push("d");
  assert.deepEqual(
    artifactListOf(read(), []).shown.map((entry) => entry.path),
    ["b.png", "a.png"],
  );
});
