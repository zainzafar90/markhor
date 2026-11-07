import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { foldTurns } from "./turn-fold.ts";

type Spec = { id: string; block: Block };

function base(id: string, ordinal: number, runId: string | null): Omit<Block, "kind"> {
  return { block_id: id, ordinal, command_id: null, run_id: runId };
}

function text(id: string, ordinal: number, run = "r"): Spec {
  return { id, block: { ...base(id, ordinal, run), kind: "assistant_text", text: id } };
}

function thought(id: string, ordinal: number): Spec {
  return { id, block: { ...base(id, ordinal, "r"), kind: "reasoning", text: id } };
}

function tool(id: string, ordinal: number, name = "Bash", failed = false): Spec {
  return {
    id,
    block: {
      ...base(id, ordinal, "r"),
      kind: "tool",
      tool_id: id,
      name,
      input_preview: "{}",
      input_blob_id: null,
      is_error: failed,
      output_preview: "",
      blob_id: null,
    },
  };
}

function status(ordinal: number, how: "completed" | "failed" | "interrupted" = "completed"): Spec {
  const id = `run:${ordinal}`;

  return {
    id,
    block: { ...base(id, ordinal, "r"), kind: "run_status", status: how, error: null },
  };
}

function approval(ordinal: number, state: "pending" | "allowed" | "expired"): Spec {
  const id = `apr:${ordinal}`;

  return {
    id,
    block: {
      ...base(id, ordinal, "r"),
      kind: "approval",
      approval_id: "a",
      tool_name: "Bash",
      summary: "",
      status: state,
      can_allow_session: false,
    },
  };
}

function user(ordinal: number): Spec {
  return {
    id: `cmd:${ordinal}`,
    block: {
      ...base(`cmd:${ordinal}`, ordinal, null),
      kind: "user_text",
      text: "hi",
      status: "completed",
      recovery: null,
    },
  };
}

function fold(specs: Spec[], mode: "folded" | "open" = "folded") {
  const map = new Map(specs.map((spec) => [spec.id, spec.block]));

  return foldTurns(
    specs.map((spec) => spec.id),
    map,
    mode,
  );
}

test("a completed turn hides its work and keeps the answer and the status", () => {
  const found = fold([
    user(1),
    text("t0", 2),
    tool("a", 3),
    thought("th", 4),
    tool("b", 5),
    text("final", 6),
    status(7),
  ]);

  assert.deepEqual([...found.work.keys()], ["t0", "a", "th", "b"]);
  assert.equal(found.work.get("a")?.ids[0], "t0");
  assert.equal(found.ends.has("run:7"), true);
});

test("a running, failed or interrupted turn never folds", () => {
  const work = [user(1), tool("a", 2), tool("b", 3), text("final", 4)];

  assert.equal(fold(work).work.size, 0);
  assert.equal(fold([...work, status(5, "failed")]).work.size, 0);
  assert.equal(fold([...work, status(5, "interrupted")]).work.size, 0);
});

test("a turn with an approval that nobody answered stays open", () => {
  const body = [tool("a", 2), tool("b", 3), text("final", 5), status(6)];

  assert.equal(
    fold([user(1), ...body.slice(0, 2), approval(4, "pending"), ...body.slice(2)]).work.size,
    0,
  );
  assert.equal(
    fold([user(1), ...body.slice(0, 2), approval(4, "expired"), ...body.slice(2)]).work.size,
    0,
  );
  assert.equal(
    fold([user(1), ...body.slice(0, 2), approval(4, "allowed"), ...body.slice(2)]).work.size,
    2,
  );
});

test("the plan card stays visible", () => {
  const found = fold([
    user(1),
    tool("a", 2),
    tool("plan", 3, "ExitPlanMode"),
    text("final", 4),
    status(5),
  ]);

  assert.deepEqual([...found.work.keys()], ["a"]);
});

test("a turn that ends on a tool folds all of it and still has its status row", () => {
  const found = fold([user(1), text("t0", 2), tool("a", 3), tool("b", 4), status(5)]);

  assert.deepEqual([...found.work.keys()], ["t0", "a", "b"]);
  assert.equal(found.ends.size, 1);
});

test("a turn that is only an answer has nothing to fold", () => {
  const found = fold([user(1), text("final", 2), status(3)]);

  assert.equal(found.work.size, 0);
  assert.equal(found.ends.size, 0);
});

test("a steering message inside the turn stays out of the fold", () => {
  const found = fold([user(1), tool("a", 2), user(3), tool("b", 4), text("final", 5), status(6)]);

  assert.deepEqual([...found.work.keys()], ["a", "b"]);
});

test("the Open setting folds nothing", () => {
  assert.equal(fold([user(1), tool("a", 2), text("final", 3), status(4)], "open").work.size, 0);
});

test("a failed tool stays out of the fold, in view", () => {
  const found = fold([
    user(1),
    tool("a", 2, "Bash", true),
    tool("b", 3),
    text("final", 4),
    status(5),
  ]);

  assert.deepEqual([...found.work.keys()], ["b"]);
});

test("a turn with rewound blocks is left alone", () => {
  const specs = [user(1), tool("a", 2), text("final", 3), status(4)];
  const map = new Map(specs.map((spec) => [spec.id, spec.block]));
  const found = foldTurns(
    specs.map((spec) => spec.id),
    map,
    "folded",
    (id) => id === "a",
  );

  assert.equal(found.work.size, 0);
});
