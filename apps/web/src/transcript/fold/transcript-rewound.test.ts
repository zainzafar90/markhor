import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { groupSlots } from "../tool/tool-groups.ts";
import { rewoundSpans } from "./transcript-rewound.ts";
import { transcriptRows } from "../view/transcript-rows.ts";

const NONE = new Map();

function text(id: string, rewound?: string): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "assistant_text",
    text: id,
    ...(rewound !== undefined && { rewound }),
  };
}

function user(id: string, status: "completed" | "delivered", rewound?: string): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: id,
    run_id: null,
    kind: "user_text",
    text: id,
    status,
    recovery: null,
    ...(rewound !== undefined && { rewound }),
  };
}

function spansOf(blocks: Block[]) {
  const byId = new Map(blocks.map((block) => [block.block_id, block]));
  const folded = new Set(
    blocks.filter((block) => block.rewound !== undefined).map((b) => b.block_id),
  );

  return {
    order: blocks.map((block) => block.block_id),
    spans: rewoundSpans([...byId.keys()], (id) => byId.get(id), folded),
  };
}

test("consecutive blocks of one rewind make one span that counts turns, not steers", () => {
  const { spans } = spansOf([
    text("a"),
    user("u1", "completed", "r1"),
    text("t1", "r1"),
    user("steer", "delivered", "r1"),
    user("u2", "completed", "r1"),
    text("t2", "r1"),
  ]);
  const span = spans.get("u1");

  assert.equal(span?.turns, 2);
  assert.deepEqual(span?.ids, ["u1", "t1", "steer", "u2", "t2"]);
  assert.equal(spans.has("a"), false);
});

test("two rewinds side by side stay two spans, each with its own id", () => {
  const { spans } = spansOf([
    user("u1", "completed", "r1"),
    text("t1", "r1"),
    user("u2", "completed", "r2"),
    text("t2", "r2"),
  ]);

  assert.equal(spans.get("u1")?.rewindId, "r1");
  assert.equal(spans.get("u2")?.rewindId, "r2");
  assert.notEqual(spans.get("u1")?.key, spans.get("u2")?.key);
});

test("a queued message between folded turns splits the span", () => {
  const { spans } = spansOf([
    user("u1", "completed", "r1"),
    user("queued", "completed"),
    user("u2", "completed", "r1"),
  ]);

  assert.notEqual(spans.get("u1")?.key, spans.get("u2")?.key);
});

test("a closed fold is one row, so a long rewound range mounts almost nothing", () => {
  const blocks = [text("a")];

  for (let turn = 0; turn < 500; turn += 1) {
    blocks.push(user(`u${turn}`, "completed", "r1"), text(`t${turn}`, "r1"));
  }

  const { order, spans } = spansOf(blocks);
  const rows = transcriptRows(order, groupSlots(order), NONE, { spans, shown: new Set() });

  assert.deepEqual(
    rows.map((row) => row.kind),
    ["block", "rewound"],
  );
});

test("Show lists every folded block after the row, read-only", () => {
  const { order, spans } = spansOf([
    text("a"),
    user("u1", "completed", "r1"),
    text("t1", "r1"),
    text("b"),
  ]);
  const key = spans.get("u1")?.key ?? "";
  const rows = transcriptRows(order, groupSlots(order), NONE, { spans, shown: new Set([key]) });

  assert.deepEqual(
    rows.map((row) => row.kind),
    ["block", "rewound", "folded", "folded", "block"],
  );
  assert.equal(rows[1]?.kind === "rewound" && rows[1].open, true);
});

test("without any rewind the rows are exactly what they were", () => {
  const order = ["cmd:a", "txt:a"];

  assert.deepEqual(
    transcriptRows(order, groupSlots(order), NONE).map((row) => row.kind),
    ["block", "block"],
  );
});
