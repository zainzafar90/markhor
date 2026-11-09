import assert from "node:assert/strict";
import { test } from "node:test";

import { readEvent } from "../../contract/run/event-contract.ts";
import { createBlockIndex } from "../store/transcript-blocks.ts";
import { foldEvent } from "./transcript-fold.ts";
import { fixture } from "./transcript-fold-fixture.ts";
import { REWIND_INTERRUPTED_TEXT } from "./transcript-fold-rewind.ts";

const event = readEvent(fixture("event-conversation-rewind-interrupted.json"));

test("an interrupted rewind folds into one notice", () => {
  assert.ok(event.type === "conversation.rewind_interrupted");

  const blocks = createBlockIndex();
  const [notice] = foldEvent(event, blocks);

  assert.equal(notice?.block_id, `rewind-interrupted:${event.seq}`);
  assert.equal(notice?.kind === "notice" && notice.text, REWIND_INTERRUPTED_TEXT);

  blocks.upsert([notice!]);

  assert.deepEqual(foldEvent(event, blocks), []);
});
