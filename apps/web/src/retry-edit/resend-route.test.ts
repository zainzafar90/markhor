import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import type { RewindPreview } from "../contract/transfer/rewind-contract.ts";
import { resendGate, resendRoute } from "./resend-route.ts";

type UserBlock = Extract<Block, { kind: "user_text" }>;

function preview(patch: Partial<RewindPreview> = {}): RewindPreview {
  return {
    environment_id: "e",
    run_id: "r",
    ordinal: 3,
    turns: 1,
    chat: { state: "available" },
    files: { state: "available", files: [], skipped: [] },
    ...patch,
  };
}

function prompt(extra: Partial<UserBlock> = {}): UserBlock {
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

test("the latest turn that changed no files resends with no confirm", () => {
  assert.deepEqual(resendRoute(preview()), { kind: "direct" });
});

test("an earlier turn confirms because later turns would be hidden", () => {
  assert.deepEqual(resendRoute(preview({ turns: 3 })), { kind: "confirm" });
});

test("a turn that changed files confirms so the file list is seen", () => {
  const files = [{ path: "a.txt", identity: "a", action: "write", state: "clean" } as const];

  assert.deepEqual(
    resendRoute(preview({ files: { state: "available", files: [...files], skipped: [] } })),
    {
      kind: "confirm",
    },
  );
});

test("files that were too big to save confirm so the loss is said", () => {
  assert.deepEqual(
    resendRoute(preview({ files: { state: "available", files: [], skipped: ["big.bin"] } })),
    { kind: "confirm" },
  );
});

test("files that cannot be restored confirm so the reason is said", () => {
  assert.deepEqual(
    resendRoute(preview({ files: { state: "unavailable", reason: "Saving files timed out" } })),
    { kind: "confirm" },
  );
});

test("files that do not apply go straight through on the newest turn", () => {
  const files = { state: "unavailable", reason: "No project", not_applicable: true } as const;

  assert.deepEqual(resendRoute(preview({ files })), { kind: "direct" });
  assert.deepEqual(resendRoute(preview({ files, turns: 3 })), { kind: "confirm" });
});

test("an agent that cannot cut the chat blocks the resend with its reason", () => {
  assert.deepEqual(
    resendRoute(preview({ chat: { state: "unavailable", reason: "pi cannot rewind a chat yet" } })),
    { kind: "blocked", reason: "pi cannot rewind a chat yet" },
  );
});

test("finished, failed and stopped turns offer retry and edit", () => {
  for (const status of ["completed", "failed", "interrupted"] as const) {
    assert.deepEqual(resendGate(prompt({ status }), "retry"), { kind: "on" });
    assert.deepEqual(resendGate(prompt({ status }), "edit"), { kind: "on" });
  }
});

test("steers, queued messages, running turns and folded turns offer nothing", () => {
  assert.deepEqual(resendGate(prompt({ status: "queued" }), "retry"), { kind: "hidden" });
  assert.deepEqual(resendGate(prompt({ status: "steering" }), "retry"), { kind: "hidden" });
  assert.deepEqual(resendGate(prompt({ status: "running" }), "retry"), { kind: "hidden" });
  assert.deepEqual(resendGate(prompt({ rewound: "r1" }), "retry"), { kind: "hidden" });
});

test("an unknown outcome keeps its own actions and retry says why it is off", () => {
  assert.equal(resendGate(prompt({ status: "dispatch_unknown" }), "retry").kind, "off");
});

test("a message with files cannot be resent yet and the reason says what to do", () => {
  const attachments = [
    {
      attachment_id: "00000000-0000-7000-8000-000000000001",
      name: "a.png",
      mime: "image/png",
      kind: "image",
      size: 1,
      width: 1,
      height: 1,
      thumbnail: false,
    } as const,
  ];
  const gate = resendGate(prompt({ attachments: [...attachments] }), "retry");

  assert.equal(gate.kind, "off");
  assert.match(gate.kind === "off" ? gate.reason : "", /files/);
});

test("a failed or interrupted turn with files can retry but not edit", () => {
  const attachments = [{ attachment_id: "a" }] as unknown as UserBlock["attachments"];

  for (const status of ["failed", "interrupted"] as const) {
    const block = prompt({ status, attachments });

    assert.deepEqual(resendGate(block, "retry"), { kind: "on" });
    assert.equal(resendGate(block, "edit").kind, "off");
  }
});

test("edit waits for the text to load but retry does not need it", () => {
  assert.equal(resendGate(prompt({ text: "" }), "edit").kind, "off");
  assert.deepEqual(resendGate(prompt({ text: "" }), "retry"), { kind: "on" });
});
