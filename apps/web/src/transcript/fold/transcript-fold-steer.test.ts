import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import type { EventBody, MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex, type BlockIndex } from "../store/transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import { createRunTracker } from "../run/transcript-active-run.ts";

const RUN = "01920000-0000-7000-8000-00000000f001";

function event(commandId: string, body: EventBody, runId: string | null = RUN): MarkhorEvent {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 1,
    conversation_id: "c",
    run_id: runId,
    command_id: commandId,
    at: "2026-10-25T00:00:00Z",
    ...body,
  };
}

function accepted(commandId: string, kind: "steer" | "queue_next", text: string): MarkhorEvent {
  return event(
    commandId,
    {
      type: "command.accepted",
      data: {
        command_id: commandId,
        conversation_id: "c",
        kind,
        fingerprint: "f",
        queue_position: 0,
        seq: 1,
        revision: 1,
        accepted_at: "2026-10-25T00:00:00Z",
        settings_snapshot: { harness: "claude", model: "default", cwd: "/tmp" },
        text,
      },
    },
    null,
  );
}

function running(blocks: BlockIndex): void {
  const prompt: Block = {
    block_id: "cmd:p",
    ordinal: 1,
    command_id: "p",
    run_id: RUN,
    kind: "user_text",
    text: "go",
    status: "running",
    recovery: null,
  };
  const reply: Block = {
    block_id: "txt:1",
    ordinal: 2,
    command_id: "p",
    run_id: RUN,
    kind: "assistant_text",
    text: "working",
  };

  blocks.upsert([prompt, reply]);
}

function apply(blocks: BlockIndex, next: MarkhorEvent): void {
  blocks.upsert(foldEvent(next, blocks));
}

test("an accepted steer is a steering user row at the end, never a queued one", () => {
  const blocks = createBlockIndex();

  running(blocks);
  apply(blocks, accepted("s", "steer", "use staging"));

  const row = blocks.get("cmd:s");

  assert.ok(row?.kind === "user_text");
  assert.equal(row.status, "steering");
  assert.equal(row.ordinal, 3);
  assert.deepEqual(blocks.order(), ["cmd:p", "txt:1", "cmd:s"]);
});

test("delivery marks the steer delivered and moves it below the answer so far", () => {
  const blocks = createBlockIndex();

  running(blocks);
  apply(blocks, accepted("s", "steer", "use staging"));
  blocks.upsert([
    {
      block_id: "txt:2",
      ordinal: 4,
      command_id: "p",
      run_id: RUN,
      kind: "assistant_text",
      text: "more",
    },
  ]);
  apply(blocks, event("s", { type: "run.steer_delivered", data: {} }));

  const row = blocks.get("cmd:s");

  assert.ok(row?.kind === "user_text" && row.status === "delivered");
  assert.deepEqual(blocks.order(), ["cmd:p", "txt:1", "txt:2", "cmd:s"]);
});

test("a requeued steer becomes a queued message and waits below the transcript", () => {
  const blocks = createBlockIndex();

  running(blocks);
  apply(blocks, accepted("s", "steer", "use staging"));
  apply(blocks, event("s", { type: "command.requeued", data: { queue_position: 0 } }));

  const row = blocks.get("cmd:s");

  assert.ok(row?.kind === "user_text" && row.status === "queued");
});

test("a steer row never hides the running turn from the active run lookup", () => {
  const blocks = createBlockIndex();
  const runs = createRunTracker();

  running(blocks);
  runs.trackBlocks([...blocks.order()].flatMap((id) => blocks.get(id) ?? []));
  apply(blocks, accepted("s", "steer", "use staging"));
  assert.equal(runs.activeRunId(blocks), RUN);

  apply(blocks, event("s", { type: "run.steer_delivered", data: {} }));
  assert.equal(runs.activeRunId(blocks), RUN);
});

test("a queued send carries its attachment refs into the user row", () => {
  const blocks = createBlockIndex();
  const send = accepted("q", "queue_next", "");
  const image = {
    attachment_id: "01920000-0000-7000-8000-0000000a7001",
    name: "a.png",
    mime: "image/png",
    kind: "image" as const,
    size: 10,
    width: 2,
    height: 2,
    thumbnail: true,
  };

  assert.ok(send.type === "command.accepted");
  apply(blocks, { ...send, data: { ...send.data, attachments: [image] } });

  const row = blocks.get("cmd:q");

  assert.ok(row?.kind === "user_text");
  assert.deepEqual(row.attachments, [image]);
});

test("a cancelled queued row after the prompt never hides the running turn", () => {
  const blocks = createBlockIndex();
  const runs = createRunTracker();

  running(blocks);
  runs.trackBlocks([...blocks.order()].flatMap((id) => blocks.get(id) ?? []));
  apply(blocks, accepted("q", "queue_next", "later"));
  apply(blocks, event("q", { type: "command.resolved", data: { action: "cancel" } }, null));

  const row = blocks.get("cmd:q");

  assert.ok(row?.kind === "user_text" && row.status === "cancelled");
  assert.equal(blocks.order().at(-1), "cmd:q");
  assert.equal(runs.activeRunId(blocks), RUN);
});

test("Send now turns the queued row into a steer at the end, then delivery applies", () => {
  const blocks = createBlockIndex();

  apply(blocks, accepted("q", "queue_next", "later"));
  running(blocks);
  apply(blocks, event("q", { type: "command.promoted", data: {} }));

  const row = blocks.get("cmd:q");

  assert.ok(row?.kind === "user_text" && row.status === "steering");
  assert.equal(blocks.order().at(-1), "cmd:q");
  apply(blocks, event("q", { type: "run.steer_delivered", data: {} }));
  const delivered = blocks.get("cmd:q");

  assert.ok(delivered?.kind === "user_text" && delivered.status === "delivered");
});
