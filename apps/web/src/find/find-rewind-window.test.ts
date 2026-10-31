import assert from "node:assert/strict";
import { test } from "node:test";

import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { applyTranscriptEvent } from "../transcript/store/transcript-event-apply.ts";
import { createRunTracker } from "../transcript/run/transcript-active-run.ts";
import { createFindStore } from "./find-store.ts";

test("a rewind beyond the loaded window refreshes matches in unloaded turns", async () => {
  const blocks = createBlockIndex();
  let requests = 0;
  const find = createFindStore("c", blocks, {
    debounceMs: 0,
    retryMs: 0,
    onUnauthorized: () => assert.fail("unexpected 401"),
    api: {
      findInChat: async () => {
        requests += 1;
        return {
          kind: "ok",
          status: 200,
          value: {
            environment_id: "e",
            query: "needle",
            ordinals: requests === 1 ? [100] : [],
            counts: requests === 1 ? [1] : [],
            newest_ordinal: 100,
            truncated: false,
          },
        };
      },
    },
  });

  find.open();
  find.setQuery("needle");
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(find.view().list.total, 1);
  applyTranscriptEvent(
    {
      environment_id: "e",
      journal_generation: 1,
      seq: 1,
      conversation_id: "c",
      run_id: null,
      command_id: null,
      at: "2026-10-26T00:00:00Z",
      type: "conversation.rewound",
      data: {
        rewind_id: "cut",
        drops_run: "r",
        from_ordinal: 100,
        turns: 1,
        restore_id: null,
        files_restored: 0,
        cut: null,
      },
    },
    blocks,
    createRunTracker(),
  );
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(requests, 2);
  assert.equal(find.view().list.total, 0);
  find.dispose();
});
