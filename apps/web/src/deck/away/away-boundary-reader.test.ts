import assert from "node:assert/strict";
import { test } from "node:test";

import { createBlockIndex } from "../../transcript/store/transcript-blocks.ts";
import { createAwayBoundaryReader } from "./away-boundary-reader.ts";
import { AWAY_AFTER_MS, comeBack, startClock } from "./away-clock.ts";

test("pointer input reads boundaries without scanning and keeps the idle snapshot", () => {
  const blocks = createBlockIndex();
  const reply = {
    block_id: "a",
    ordinal: 8,
    command_id: null,
    run_id: "r",
    kind: "assistant_text" as const,
    text: "streaming",
  };
  let scans = 0;
  const store = {
    blocks: {
      ...blocks,
      order() {
        scans += 1;
        return blocks.order();
      },
    },
    activeRunId: () => "r",
    phase: () => ({
      kind: "ready" as const,
      window: "latest" as const,
      hasOlder: false,
      older: { kind: "idle" as const },
    }),
    subscribePhase: () => () => {},
  };
  const sources = [
    {
      environment: { key: "mac" },
      sync: {
        warmIds: () => ["chat"],
        peek: () => store,
      },
    },
  ];
  const reader = createAwayBoundaryReader();

  blocks.upsert([reply]);
  reader.refresh(sources);

  const before = scans;
  const snapshot = reader.read();

  for (let index = 0; index < 500; index += 1) {
    assert.equal(reader.read().get("mac:chat"), 8);
  }

  assert.equal(scans, before);
  blocks.upsert([{ ...reply, block_id: "b", ordinal: 9 }]);
  assert.equal(snapshot.get("mac:chat"), 8);
  assert.equal(reader.read().get("mac:chat"), 9);
  assert.equal(comeBack(startClock(0), AWAY_AFTER_MS).since, 0);
  assert.equal(comeBack(startClock(0), 1000).since, null);
  reader.refresh([]);
  assert.equal(reader.read().size, 0);
  assert.equal(blocks.listenerCount(), 0);
  reader.refresh(sources);
  reader.dispose();
  assert.equal(blocks.listenerCount(), 0);
});
