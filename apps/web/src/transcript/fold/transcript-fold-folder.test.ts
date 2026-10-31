import assert from "node:assert/strict";
import { test } from "node:test";

import { readEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import { fixture } from "./transcript-fold-fixture.ts";

const event = readEvent(fixture("event-conversation-folder-changed.json"));

test("a folder change folds into a notice below the previous transcript block", () => {
  assert.ok(event.type === "conversation.folder_changed");

  const blocks = createBlockIndex();

  blocks.upsert([
    {
      block_id: "earlier",
      ordinal: 8,
      command_id: null,
      run_id: null,
      kind: "notice",
      text: "Earlier",
    },
  ]);

  assert.deepEqual(foldEvent(event, blocks), [
    {
      block_id: `folder:${event.seq}`,
      ordinal: 9,
      command_id: null,
      run_id: null,
      kind: "notice",
      text: `Moved from ${event.data.previous_cwd} to ${event.data.cwd}`,
    },
  ]);
});

test("replaying a folder change does not duplicate or reposition its divider", () => {
  const blocks = createBlockIndex();

  blocks.upsert(foldEvent(event, blocks));

  assert.equal(blocks.order().length, 1);
  assert.deepEqual(foldEvent(event, blocks), []);
  assert.equal(blocks.get(`folder:${event.seq}`)?.ordinal, 1);
});

test("moving back to a previous folder records a separate divider", () => {
  assert.ok(event.type === "conversation.folder_changed");

  const blocks = createBlockIndex();

  blocks.upsert(foldEvent(event, blocks));
  blocks.upsert(
    foldEvent(
      {
        ...event,
        seq: event.seq + 1,
        data: { ...event.data, previous_cwd: event.data.cwd, cwd: event.data.previous_cwd },
      },
      blocks,
    ),
  );

  assert.deepEqual(blocks.order(), [`folder:${event.seq}`, `folder:${event.seq + 1}`]);
  assert.equal(blocks.get(`folder:${event.seq + 1}`)?.ordinal, 2);
});
