import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { closingStep } from "./next-step-pick.ts";
import { NEXT_STEP_TOOL } from "../show-tool-output.ts";

const RUN = "run-1";
const STEP = { recap: "Fixed the bug.", question: "Merge it?", replies: ["Merge", "Wait"] };

type Spec = Partial<Block> & { kind: Block["kind"] };

function block(id: string, spec: Spec): Block {
  const base = { block_id: id, ordinal: 1, command_id: null, run_id: RUN };

  return { ...base, ...spec } as Block;
}

function nextStep(id: string, step: object = STEP, patch: Partial<Block> = {}): Block {
  return block(id, {
    kind: "tool",
    name: NEXT_STEP_TOOL,
    tool_id: id,
    input_preview: "",
    input_blob_id: null,
    is_error: false,
    output_preview: JSON.stringify(step),
    blob_id: null,
    ...patch,
  } as Spec);
}

function done(status: "completed" | "failed" | "interrupted", runId = RUN): Block {
  return block(`end-${runId}`, { kind: "run_status", status, error: null, run_id: runId } as Spec);
}

function user(id: string): Block {
  return block(id, { kind: "user_text", text: "hi", run_id: null } as Spec);
}

function pick(blocks: readonly Block[], active: string | null = null) {
  const lookup = new Map(blocks.map((item) => [item.block_id, item]));

  return closingStep(
    blocks.map((item) => item.block_id),
    lookup,
    active,
  );
}

test("a completed turn that ended with next_step shows its box", () => {
  const found = pick([user("u"), nextStep("n"), done("completed")]);

  assert.equal(found?.blockId, "n");
  assert.deepEqual(found?.step, STEP);
});

test("the last next_step of the turn wins", () => {
  const found = pick([nextStep("a"), nextStep("b", { recap: "Later." }), done("completed")]);

  assert.equal(found?.blockId, "b");
  assert.equal(found?.step.recap, "Later.");
});

test("a last call that falls back hides the box instead of showing an older one", () => {
  const broken = nextStep("b", STEP, { is_error: true } as Partial<Block>);

  assert.equal(pick([nextStep("a"), broken, done("completed")]), null);
});

test("failed and interrupted turns never show the box", () => {
  assert.equal(pick([nextStep("n"), done("failed")]), null);
  assert.equal(pick([nextStep("n"), done("interrupted")]), null);
});

test("anything sent after the call hides the box", () => {
  assert.equal(pick([nextStep("n"), done("completed"), user("u2")]), null);
});

test("a run in flight hides the box", () => {
  assert.equal(pick([nextStep("n"), done("completed")], "run-2"), null);
});

test("a newer turn without next_step hides an older turn's box", () => {
  const newer = [user("u2"), done("completed", "run-2")];

  assert.equal(pick([nextStep("n"), done("completed"), ...newer]), null);
});

test("a turn still waiting on its end shows nothing", () => {
  assert.equal(pick([nextStep("n")]), null);
});
