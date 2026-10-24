import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "../mock/mock-api.ts";
import { fillerTurns, seedConversation } from "../mock/mock-seed.ts";
import { createSyncSession } from "./sync-session.ts";
import { touchWarm, WARM_LIMIT } from "./warm-chats.ts";

test("the viewed chat plus 4 recent ones stay warm", () => {
  let recent: string[] = [];
  const evicted: string[] = [];

  for (const id of ["a", "b", "c", "d", "e", "f"]) {
    const touched = touchWarm(recent, id, id);

    recent = touched.recent;
    evicted.push(...touched.evicted);
  }

  assert.equal(WARM_LIMIT, 5);
  assert.deepEqual(recent, ["f", "e", "d", "c", "b"]);
  assert.deepEqual(evicted, ["a"]);
});

test("touching a warm chat makes it most recent without evicting", () => {
  const touched = touchWarm(["c", "b", "a"], "a", "a");

  assert.deepEqual(touched, { recent: ["a", "c", "b"], evicted: [] });
});

test("a preload never evicts the viewed chat", () => {
  const touched = touchWarm(["e", "d", "c", "b", "a"], "x", "a");

  assert.deepEqual(touched.recent, ["x", "e", "d", "c", "a"]);
  assert.deepEqual(touched.evicted, ["b"]);
});

test("an evicted transcript is disposed with no listeners left", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const ids = Array.from({ length: 6 }, (_, index) =>
    seedConversation(api, `Chat ${index}`, fillerTurns(3)),
  );
  const sync = createSyncSession({
    api,
    onCommandAccepted: () => {},
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const first = sync.view(ids[0] ?? "");

  await new Promise((resolve) => setTimeout(resolve, 20));

  const unsubscribe = [
    first.subscribePhase(() => {}),
    first.blocks.subscribeOrder(() => {}),
    first.blocks.subscribeAny(() => {}),
    first.blocks.subscribeBlock(first.blocks.order()[0] ?? "", () => {}),
  ];

  assert.equal(first.listenerCount(), 4);
  assert.ok(first.blocks.order().length > 0);

  ids.slice(1).forEach((id) => sync.view(id));

  assert.deepEqual(sync.warmIds(), ids.slice(1).toReversed());
  assert.equal(first.listenerCount(), 0);
  assert.equal(first.blocks.order().length, 0);
  assert.notEqual(sync.view(ids[0] ?? ""), first);
  unsubscribe.forEach((stop) => stop());
});
