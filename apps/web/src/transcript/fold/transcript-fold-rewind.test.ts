import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { readEvent, type MarkhorEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex, type BlockIndex } from "../store/transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import { fixture } from "./transcript-fold-fixture.ts";
import { REWIND_INTERRUPTED_TEXT } from "./transcript-fold-rewind.ts";

function base(): Omit<MarkhorEvent, "type" | "data"> {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 1,
    conversation_id: "c",
    run_id: null,
    command_id: null,
    at: "2026-10-26T09:31:00.000Z",
  };
}

function prompt(
  ordinal: number,
  extra: Partial<Extract<Block, { kind: "user_text" }>> = {},
): Block {
  return {
    block_id: `cmd:${ordinal}`,
    ordinal,
    command_id: String(ordinal),
    run_id: null,
    kind: "user_text",
    text: `prompt ${ordinal}`,
    status: "completed",
    recovery: null,
    ...extra,
  };
}

function reply(ordinal: number): Block {
  return {
    block_id: `txt:${ordinal}`,
    ordinal,
    command_id: null,
    run_id: "r",
    kind: "assistant_text",
    text: `reply ${ordinal}`,
  };
}

function rewound(rewindId: string, fromOrdinal: number): MarkhorEvent {
  return {
    ...base(),
    type: "conversation.rewound",
    data: {
      rewind_id: rewindId,
      drops_run: "run",
      from_ordinal: fromOrdinal,
      turns: 1,
      restore_id: null,
      files_restored: 0,
      cut: null,
    },
  };
}

function undone(rewindId: string): MarkhorEvent {
  return { ...base(), type: "conversation.rewind_undone", data: { rewind_id: rewindId } };
}

function apply(index: BlockIndex, event: MarkhorEvent): void {
  index.upsert(foldEvent(event, index));
}

function chat(): BlockIndex {
  const index = createBlockIndex();

  index.upsert([prompt(1), reply(2), prompt(3), reply(4), prompt(5), reply(6)]);

  return index;
}

function folded(index: BlockIndex): string[] {
  return index.order().filter((id) => index.get(id)?.rewound !== undefined);
}

test("a rewind folds the turn and every later block, and nothing before it", () => {
  const index = chat();

  apply(index, rewound("r1", 3));

  assert.deepEqual(folded(index), ["cmd:3", "txt:4", "cmd:5", "txt:6"]);
});

test("a queued message stays shown when the turns before it fold", () => {
  const index = chat();

  index.upsert([prompt(7, { status: "queued" })]);
  apply(index, rewound("r1", 3));

  assert.equal(index.get("cmd:7")?.rewound, undefined);
});

test("a later rewind folds only what is still shown and keeps the first rewind's mark", () => {
  const index = chat();

  apply(index, rewound("r1", 5));
  apply(index, rewound("r2", 3));

  assert.equal(index.get("cmd:5")?.rewound, "r1");
  assert.equal(index.get("cmd:3")?.rewound, "r2");
});

test("undo shows again only the blocks that rewind folded", () => {
  const index = chat();

  apply(index, rewound("r1", 5));
  apply(index, rewound("r2", 3));
  apply(index, undone("r2"));

  assert.deepEqual(folded(index), ["cmd:5", "txt:6"]);
  assert.equal("rewound" in (index.get("cmd:3") ?? {}), false);
});

test("a folded prompt is no longer the newest prompt", () => {
  const index = chat();

  assert.equal(index.newestPrompt()?.block_id, "cmd:5");

  apply(index, rewound("r1", 5));

  assert.equal(index.newestPrompt()?.block_id, "cmd:3");
});

test("the newest user ordinal skips folded messages, which is what a rewind checks", () => {
  const index = chat();

  assert.equal(index.newestUserOrdinal(), 5);

  apply(index, rewound("r1", 3));

  assert.equal(index.newestUserOrdinal(), 1);
});

test("listeners hear a fold only when a flag really changed", () => {
  const index = chat();
  let heard = 0;

  index.subscribeRewound(() => {
    heard += 1;
  });
  index.upsert([reply(8)]);
  apply(index, rewound("r1", 3));
  apply(index, rewound("r1", 3));

  assert.equal(heard, 1);
});

test("a rewind for turns that are not loaded changes nothing", () => {
  const index = createBlockIndex();

  assert.deepEqual(foldEvent(rewound("r1", 3), index), []);
});

const interrupted = readEvent(fixture("event-conversation-rewind-interrupted.json"));

test("an interrupted rewind folds into one notice", () => {
  assert.ok(interrupted.type === "conversation.rewind_interrupted");

  const blocks = createBlockIndex();
  const [notice] = foldEvent(interrupted, blocks);

  assert.equal(notice?.block_id, `rewind-interrupted:${interrupted.seq}`);
  assert.equal(notice?.kind === "notice" && notice.text, REWIND_INTERRUPTED_TEXT);

  blocks.upsert([notice!]);

  assert.deepEqual(foldEvent(interrupted, blocks), []);
});
