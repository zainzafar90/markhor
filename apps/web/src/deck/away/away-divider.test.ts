import assert from "node:assert/strict";
import { test } from "node:test";

import { createBlockIndex } from "../../transcript/store/transcript-blocks.ts";
import { groupSlots } from "../../transcript/tool/tool-groups.ts";
import { transcriptRows } from "../../transcript/view/transcript-rows.ts";
import { awayDividerKey, awayPromptOrdinal, captureAwayOrdinals } from "./away-divider.ts";

test("unvisited history locates a new turn by its sent time", () => {
  const blocks = createBlockIndex();
  const since = Date.parse("2026-10-29T10:00:00Z");

  blocks.upsert(
    [1, 2, 3].map((ordinal) => ({
      block_id: `u${ordinal}`,
      ordinal,
      command_id: null,
      run_id: null,
      kind: "user_text" as const,
      status: "completed" as const,
      text: "prompt",
      recovery: null,
      sent_at: new Date(since + (ordinal - 2) * 60 * 60_000).toISOString(),
    })),
  );

  assert.equal(awayPromptOrdinal(blocks, since), 2);
  assert.equal(awayPromptOrdinal(blocks, since + 3 * 60 * 60_000), null);
});

test("new-since divider sits inside history before the first unseen block", () => {
  const blocks = createBlockIndex();

  blocks.upsert(
    [1, 2, 3].map((ordinal) => ({
      block_id: `a${ordinal}`,
      ordinal,
      command_id: null,
      run_id: null,
      kind: "assistant_text" as const,
      text: `reply ${ordinal}`,
    })),
  );

  const rows = transcriptRows(blocks.order(), groupSlots(blocks.order()), new Map());

  assert.equal(awayDividerKey(rows, blocks, 2), "a2");
  assert.equal(awayDividerKey(rows, blocks, 1), "a1");
  assert.equal(awayDividerKey(rows, blocks, 4), null);
  assert.equal(awayDividerKey([], blocks, 1), null);
});

test("away boundaries read only warm latest histories without starting queries", () => {
  const blocks = createBlockIndex();

  blocks.upsert([
    {
      block_id: "a",
      ordinal: 8,
      command_id: null,
      run_id: null,
      kind: "assistant_text",
      text: "seen",
    },
  ]);

  const source = {
    environment: { key: "mac" },
    sync: {
      warmIds: () => ["ready", "history", "loading"],
      peek: (id: string) => ({
        blocks,
        activeRunId: () => null,
        phase: () => {
          if (id === "loading") {
            return { kind: "loading" as const };
          }

          return {
            kind: "ready" as const,
            window: id === "history" ? ("history" as const) : ("latest" as const),
            hasOlder: false,
            older: { kind: "idle" as const },
          };
        },
      }),
    },
  };

  assert.deepEqual([...captureAwayOrdinals([source])], [["mac:ready", 9]]);
});

test("queued prompts do not move the divider past a streaming reply", () => {
  const blocks = createBlockIndex();

  blocks.upsert([
    {
      block_id: "reply",
      ordinal: 8,
      command_id: null,
      run_id: "run",
      kind: "assistant_text",
      text: "partial",
    },
    {
      block_id: "queued",
      ordinal: 100,
      command_id: null,
      run_id: null,
      kind: "user_text",
      text: "later",
      status: "queued",
      recovery: null,
    },
  ]);

  const source = {
    environment: { key: "mac" },
    sync: {
      warmIds: () => ["stream"],
      peek: () => ({
        blocks,
        activeRunId: () => "run",
        phase: () => ({
          kind: "ready" as const,
          window: "latest" as const,
          hasOlder: false,
          older: { kind: "idle" as const },
        }),
      }),
    },
  };

  assert.equal(captureAwayOrdinals([source]).get("mac:stream"), 8);
});

test("cold conversation includes the turn underway before the break", () => {
  const blocks = createBlockIndex();
  const since = Date.parse("2026-10-29T10:00:00Z");

  blocks.upsert([
    {
      block_id: "prompt",
      ordinal: 7,
      command_id: null,
      run_id: "r",
      kind: "user_text",
      text: "work",
      status: "completed",
      recovery: null,
      sent_at: new Date(since - 60_000).toISOString(),
    },
    {
      block_id: "reply",
      ordinal: 8,
      command_id: null,
      run_id: "r",
      kind: "assistant_text",
      text: "finished while away",
    },
    {
      block_id: "queued",
      ordinal: 9,
      command_id: null,
      run_id: null,
      kind: "user_text",
      text: "later",
      status: "queued",
      recovery: null,
    },
  ]);

  assert.equal(awayPromptOrdinal(blocks, since, true), 7);
  assert.equal(awayPromptOrdinal(blocks, since), null);
  blocks.upsert([{ ...blocks.get("prompt")!, rewound: "rewind" }]);
  assert.equal(awayPromptOrdinal(blocks, since, true), null);
});
