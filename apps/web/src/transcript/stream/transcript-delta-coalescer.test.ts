import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlockPage } from "../../contract/run/block-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createTranscriptStore } from "../store/transcript-store.ts";
import {
  browserFrames,
  createDeltaCoalescer,
  isDelta,
  type DeltaEvent,
  type FrameScheduler,
} from "./transcript-delta-coalescer.ts";

const FIXTURES = new URL("../../../../../crates/contract/fixtures/", import.meta.url);
const page = readBlockPage(JSON.parse(readFileSync(new URL("block-page.json", FIXTURES), "utf8")));

function delta(
  seq: number,
  blockId: string,
  text: string,
  type: DeltaEvent["type"] = "run.text",
): DeltaEvent {
  return {
    environment_id: "e1",
    journal_generation: 1,
    seq,
    conversation_id: "c1",
    run_id: "r1",
    command_id: null,
    at: "2026-10-24T03:00:00Z",
    type,
    data: { block_id: blockId, text },
  };
}

function fakeFrames(): { frames: FrameScheduler; pending(): number; fire(): void } {
  const waiting = new Map<number, () => void>();
  let next = 1;

  return {
    frames: {
      request(run) {
        waiting.set(next, run);
        next += 1;

        return next - 1;
      },
      cancel: (handle) => void waiting.delete(handle),
    },
    pending: () => waiting.size,
    fire() {
      const due = [...waiting.values()];

      waiting.clear();
      due.forEach((run) => run());
    },
  };
}

function applied(): { seen: DeltaEvent[][]; apply(events: DeltaEvent[]): void } {
  const seen: DeltaEvent[][] = [];

  return { seen, apply: (events) => void seen.push(events) };
}

test("many deltas for one block flush as one event on the next frame", () => {
  const rig = fakeFrames();
  const sink = applied();
  const coalescer = createDeltaCoalescer(sink.apply, rig.frames);

  for (const [index, text] of ["a", "b", "c"].entries()) {
    coalescer.push(delta(index + 1, "txt:1", text));
  }

  assert.equal(sink.seen.length, 0);
  assert.equal(rig.pending(), 1);
  rig.fire();
  assert.equal(sink.seen.length, 1);
  assert.deepEqual(
    sink.seen[0]?.map((event) => [event.seq, event.data]),
    [[3, { block_id: "txt:1", text: "abc" }]],
  );
});

test("blocks keep the order they were first seen in", () => {
  const rig = fakeFrames();
  const sink = applied();
  const coalescer = createDeltaCoalescer(sink.apply, rig.frames);

  coalescer.push(delta(1, "txt:1", "a"));
  coalescer.push(delta(2, "rsn:1", "x", "run.reasoning"));
  coalescer.push(delta(3, "txt:1", "b"));
  rig.fire();

  assert.deepEqual(
    sink.seen[0]?.map((event) => event.type),
    ["run.text", "run.reasoning"],
  );
});

test("nothing is scheduled when idle, and a flush clears the frame", () => {
  const rig = fakeFrames();
  const sink = applied();
  const coalescer = createDeltaCoalescer(sink.apply, rig.frames);

  coalescer.flush();
  assert.equal(rig.pending(), 0);
  assert.equal(sink.seen.length, 0);

  coalescer.push(delta(1, "txt:1", "a"));
  coalescer.flush();
  assert.equal(sink.seen.length, 1);
  assert.equal(rig.pending(), 0);

  rig.fire();
  assert.equal(sink.seen.length, 1);
});

test("dispose drops what is pending and cancels the frame", () => {
  const rig = fakeFrames();
  const sink = applied();
  const coalescer = createDeltaCoalescer(sink.apply, rig.frames);

  coalescer.push(delta(1, "txt:1", "a"));
  coalescer.dispose();
  rig.fire();

  assert.equal(rig.pending(), 0);
  assert.equal(sink.seen.length, 0);
});

test("without frames every delta applies at once", () => {
  const sink = applied();
  const coalescer = createDeltaCoalescer(sink.apply, null);

  coalescer.push(delta(1, "txt:1", "a"));
  coalescer.push(delta(2, "txt:1", "b"));

  assert.equal(sink.seen.length, 2);
});

test("only text and reasoning events are deltas", () => {
  assert.ok(isDelta(delta(1, "b", "a")));
  assert.ok(isDelta(delta(1, "b", "a", "run.reasoning")));
  assert.ok(!isDelta({ ...delta(1, "b", "a"), type: "queue.resumed", data: {} } as MarkhorEvent));
});

async function liveStore(rig: ReturnType<typeof fakeFrames>) {
  const store = createTranscriptStore("c1", {
    getBlocks: async () => ({
      kind: "ok",
      status: 200,
      value: { ...page, seq: 0, blocks: [], next_before: null },
    }),
    onUnauthorized: () => assert.fail("unexpected 401"),
    frames: rig.frames,
  });

  await store.load();

  return store;
}

test("the store shows a streamed block once per frame, not once per delta", async () => {
  const rig = fakeFrames();
  const store = await liveStore(rig);
  let wakes = 0;

  store.blocks.subscribeAny(() => {
    wakes += 1;
  });
  ["a", "b", "c", "d"].forEach((text, index) => store.applyEvent(delta(index + 1, "txt:1", text)));

  assert.equal(wakes, 0);
  assert.equal(store.blocks.get("txt:1"), undefined);
  rig.fire();
  assert.equal(wakes, 1);
  assert.equal(store.appliedSeq(), 4);
  const block = store.blocks.get("txt:1");

  assert.ok(block?.kind === "assistant_text");
  assert.equal(block.text, "abcd");
});

test("an event after deltas applies the deltas first, in order", async () => {
  const rig = fakeFrames();
  const store = await liveStore(rig);

  store.applyEvent(delta(1, "txt:1", "hi"));
  store.applyEvent({
    ...delta(2, "txt:1", ""),
    type: "run.ended",
    data: { status: "completed", error: null },
  });

  assert.ok(store.blocks.get("txt:1"));
  assert.equal(rig.pending(), 0);
});

test("a page load does not apply a delta twice", async () => {
  const rig = fakeFrames();
  const store = await liveStore(rig);

  store.applyEvent(delta(1, "txt:1", "hi"));
  await store.load();
  rig.fire();

  const block = store.blocks.get("txt:1");

  assert.ok(block === undefined || (block.kind === "assistant_text" && block.text === "hi"));
});

test("browser frames flush at once, then at most one flush per frame", async () => {
  const queued: (() => void)[] = [];
  const original = globalThis.requestAnimationFrame;

  globalThis.requestAnimationFrame = ((run: () => void) => queued.push(run)) as never;

  try {
    const frames = browserFrames();
    const flushed: number[] = [];

    assert.ok(frames);

    const coalescer = createDeltaCoalescer((due) => flushed.push(due.length), frames);

    for (let frame = 0; frame < 3; frame += 1) {
      for (let index = 0; index < 20; index += 1) {
        coalescer.push(delta(frame * 20 + index + 1, `b${index}`, "x"));
        await Promise.resolve();
      }

      queued.splice(0).forEach((run) => run());
    }

    assert.deepEqual(flushed, [1, 19, 20, 20]);
  } finally {
    globalThis.requestAnimationFrame = original;
  }
});
