import assert from "node:assert/strict";
import { test } from "node:test";

import { readBlock } from "../../contract/run/block-contract.ts";
import { readEvent } from "../../contract/run/event-contract.ts";
import { runEndLabel } from "./run-end-label.ts";

const RUN = "0190f0a0-0000-7000-8000-000000000001";

test("a classified failure names its reason so the chat says why", () => {
  assert.equal(
    runEndLabel({ status: "failed", error: "resets at 5pm", reason: "usage_limit" }),
    "Run failed · usage limit",
  );
  assert.equal(
    runEndLabel({ status: "interrupted", error: null, reason: "aborted" }),
    "Run interrupted · stopped by the agent",
  );
  assert.equal(runEndLabel({ status: "failed", error: "boom" }), "Run failed");
});

test("run status blocks read an optional reason and notices read their text", () => {
  const base = { ordinal: 3, command_id: null, run_id: RUN };
  const limited = readBlock(
    {
      ...base,
      block_id: `run:${RUN}`,
      kind: "run_status",
      status: "failed",
      error: null,
      reason: "signed_out",
    },
    "block",
  );
  const plain = readBlock(
    { ...base, block_id: `run:${RUN}`, kind: "run_status", status: "failed", error: null },
    "block",
  );
  const notice = readBlock(
    { ...base, block_id: `ntc:${RUN}:0`, kind: "notice", text: "fresh" },
    "block",
  );

  assert.ok(limited.kind === "run_status" && limited.reason === "signed_out");
  assert.ok(plain.kind === "run_status" && plain.reason === undefined);
  assert.ok(notice.kind === "notice" && notice.text === "fresh");
  assert.throws(() =>
    readBlock(
      { ...base, block_id: "x", kind: "run_status", status: "failed", error: null, reason: "nope" },
      "block",
    ),
  );
});

test("run.notice and a reasoned run.ended parse from the journal", () => {
  const envelope = {
    environment_id: RUN,
    journal_generation: 1,
    seq: 9,
    conversation_id: RUN,
    run_id: RUN,
    command_id: RUN,
    at: "2026-10-25T10:00:00Z",
  };
  const notice = readEvent({
    ...envelope,
    type: "run.notice",
    data: { block_id: `ntc:${RUN}:0`, kind: "context_lost", text: "started fresh" },
  });
  const ended = readEvent({
    ...envelope,
    type: "run.ended",
    data: { status: "failed", error: "slow down", reason: "rate_limit" },
  });

  assert.ok(notice.type === "run.notice" && notice.data.kind === "context_lost");
  assert.ok(ended.type === "run.ended" && ended.data.reason === "rate_limit");
});
