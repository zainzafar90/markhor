import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { BlockPage } from "../contract/run/block-contract.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { fillerTurns, seedConversation } from "../mock/mock-seed.ts";
import { manualClock, memoryStorage, settle } from "../send/send-test-kit.ts";
import type { SnapshotCache } from "../sync/snapshot-cache.ts";
import { createAppSession } from "./app-session.ts";

function recordingSnapshots(): SnapshotCache & { saved: string[]; closed: () => boolean } {
  const saved: string[] = [];
  let closed = false;

  return {
    saved,
    closed: () => closed,
    read: () => Promise.resolve(null),
    save: (id) => {
      saved.push(id);
      return Promise.resolve();
    },
    retain: () => Promise.resolve(),
    clear: () => Promise.resolve(),
    close: () => {
      closed = true;
      return Promise.resolve();
    },
  };
}

test("a transcript load that lands after close saves nothing and the cache is closed", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = seedConversation(api, "Chat", fillerTurns(2));
  const getBlocks = api.getBlocks;
  const gate = Promise.withResolvers<void>();

  api.getBlocks = async (...args): Promise<ApiResult<BlockPage>> => {
    await gate.promise;
    return getBlocks(...args);
  };

  const snapshots = recordingSnapshots();
  const session = createAppSession({
    environment: { key: "https://mac:7420", label: "mac", current: false },
    api,
    storage: memoryStorage(),
    clock: manualClock(),
    onConversationsChanged: () => undefined,
    onUnauthorized: () => undefined,
    snapshots,
  });

  session.sync.view(id);
  await session.close();
  gate.resolve();
  await settle();

  assert.deepEqual(snapshots.saved, []);
  assert.equal(snapshots.closed(), true);
});
