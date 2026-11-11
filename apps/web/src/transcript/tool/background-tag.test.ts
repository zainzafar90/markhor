import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { ToolFacts } from "../../contract/run/tool-facts-contract.ts";
import { backgroundTag, taskIdOf } from "./background-tag.ts";

type Tool = Extract<Block, { kind: "tool" }>;

function tool(facts: Partial<ToolFacts>, output: string | null, error = false, run = "r"): Tool {
  return {
    block_id: "tool:r:1",
    ordinal: 1,
    command_id: null,
    run_id: run,
    kind: "tool",
    tool_id: "t1",
    name: "Bash",
    input_preview: "{}",
    input_blob_id: null,
    is_error: output === null ? null : error,
    output_preview: output,
    blob_id: null,
    facts: { kind: "command", target: "pnpm dev", added: null, removed: null, ...facts },
  };
}

const STARTED = "Command running in background with ID: bg1. Output is being written to: /tmp/x";
const background = (output: string | null = STARTED): Tool => tool({ background: true }, output);
const stop = (id: string, run = "r"): Block => tool({ kind: "other", stops: id }, "ok", false, run);

test("the task id comes from the start result", () => {
  assert.equal(taskIdOf(STARTED), "bg1");
  assert.equal(taskIdOf("Command running in background with ID: bash_2"), "bash_2");
  assert.equal(taskIdOf("done"), null);
  assert.equal(taskIdOf(null), null);
});

test("an ordinary command has no tag", () => {
  assert.equal(backgroundTag(tool({}, "ok"), [], true), null);
});

test("a background task runs while the run is live", () => {
  assert.equal(backgroundTag(background(), [], true), "Running");
  assert.equal(backgroundTag(background(null), [], true), "Running");
});

test("it stops when its run ends", () => {
  assert.equal(backgroundTag(background(), [], false), "Stopped");
});

test("a stop call for its id stops it, another id does not", () => {
  assert.equal(backgroundTag(background(), [stop("bg1")], true), "Stopped");
  assert.equal(backgroundTag(background(), [stop("bg9")], true), "Running");
  assert.equal(backgroundTag(background(), [stop("bg1", "other")], true), "Running");
});

test("a background start that failed has no tag", () => {
  assert.equal(backgroundTag(tool({ background: true }, "nope", true), [], true), null);
});
