import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import { familyKey } from "../environments/env-query-keys.ts";
import {
  invalidateSchedule,
  listRefetchMs,
  resumeOfferKey,
  scheduleListKey,
  scheduleRunsKey,
  SCHEDULE_REFRESH_MS,
} from "./schedule-queries.ts";

test("an open list refetches every 15 seconds so another device's change shows", () => {
  assert.equal(SCHEDULE_REFRESH_MS, 15_000);
  assert.equal(listRefetchMs("open"), 15_000);
});

test("a chat header does not poll, so every open chat is not a timer", () => {
  assert.equal(listRefetchMs("passive"), false);
});

test("a write refreshes the list and every task's runs, but only on its own server", async () => {
  const client = new QueryClient();
  const keys = [scheduleListKey("a"), scheduleRunsKey("a", "t1"), scheduleListKey("b")];

  for (const key of keys) {
    client.setQueryData(key, "data");
  }

  await invalidateSchedule(client, "a");

  const stale = keys.map((key) => client.getQueryState(key)?.isInvalidated);

  assert.deepEqual(stale, [true, true, false]);
  client.clear();
});

test("the resume offer lives outside the schedule family, so a task write cannot show a stale offer as fresh", () => {
  const offer = resumeOfferKey("a", "chat-1");
  const family = familyKey("a", "schedule");

  assert.notDeepEqual(offer.slice(0, family.length), family);
});
