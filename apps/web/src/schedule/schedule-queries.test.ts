import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import { familyKey } from "../environments/env-query-keys.ts";
import {
  invalidateSchedule,
  resumeOfferKey,
  scheduleListKey,
  scheduleListQuery,
  scheduleRunsKey,
} from "./schedule-queries.ts";

test("no list polls: schedule.changed events carry another device's change", () => {
  const session = { environment: { key: "test" } } as AppSession;

  assert.equal(scheduleListQuery(session, "open").refetchInterval, undefined);
  assert.equal(scheduleListQuery(session, "passive").refetchInterval, undefined);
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
