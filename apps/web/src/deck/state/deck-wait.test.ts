import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";
import { chat, env, NOW } from "../../conversations/sidebar-groups-fixture.ts";
import { summaryRows } from "../../conversations/sidebar-chat-rows.ts";
import { dismissAway, showAway } from "../away/away-store.ts";
import * as next from "../card/deck-next-up.ts";

test("next up keeps the first observed wait despite later activity", () => {
  const waits = new Map<string, number>();
  const first: ConversationSummary = {
    ...chat("first", null, new Date(NOW).toISOString()),
    status: "needs_attention",
    attention: "approval",
  };
  const second = { ...first, conversation_id: "second" };

  assert.equal(typeof next.observeWaits, "function");
  next.observeWaits(summaryRows(env({ chats: [first] }), NOW), waits, NOW);

  const rows = summaryRows(
    env({ chats: [{ ...first, last_activity_at: new Date(NOW + 3_000).toISOString() }, second] }),
    NOW + 1_000,
  );

  next.observeWaits(rows, waits, NOW + 1_000);
  assert.equal(next.nextUp(rows, null, waits)?.id, "first");
  assert.equal(next.nextUp(rows, "first", waits)?.id, "second");
  next.observeWaits([{ ...rows[0]!, status: "idle", attention: null }], waits, NOW + 2_000);
  next.observeWaits(rows, waits, NOW + 4_000);
  assert.equal(next.nextUp(rows, null, waits)?.id, "second");

  const tied = new Map<string, number>();

  next.observeWaits(rows, tied, NOW);
  assert.equal(next.nextUp(rows, null, tied)?.id, "second");
});

test("unobserved waits fall back to activity and environments have separate waits", () => {
  const rows = summaryRows(
    env({ chats: [{ ...chat("same", null, new Date(NOW).toISOString()), attention: "question" }] }),
    NOW,
  );
  const remote = {
    ...rows[0]!,
    envKey: "remote",
    lastActivityAt: new Date(NOW - 1_000).toISOString(),
  };

  assert.equal(next.nextUp([...rows, remote], null)?.envKey, "remote");
  assert.equal(
    next.nextUp([...rows, remote], null, new Map([["vps:same", NOW - 2_000]]))?.envKey,
    "vps",
  );
});

test("wait observations use the session time rather than the minute display clock", (context) => {
  context.mock.method(Date, "now", () => NOW + 1_234);

  const rows = summaryRows(
    env({
      chats: [
        {
          ...chat("ask", null, new Date(NOW).toISOString()),
          status: "needs_attention",
        },
      ],
    }),
    NOW,
  );
  const waits = new Map<string, number>();

  next.observeWaits(rows, waits);
  assert.equal(waits.get("vps:ask"), NOW + 1_234);
});

test("next Deck chat catches up before next up and falls back when done or dismissed", () => {
  assert.equal(typeof next.nextDeckChat, "function");

  const rows = summaryRows(
    env({
      chats: [{ ...chat("next-up", null, new Date(NOW).toISOString()), attention: "approval" }],
    }),
    NOW,
  );
  const changed = { key: "vps:away", envKey: "vps", id: "away", reason: "finished" as const };

  showAway(1, 2, [changed]);
  assert.equal(next.nextDeckChat(rows, null)?.id, "away");
  assert.equal(next.nextDeckChat(rows, "away")?.id, "next-up");

  showAway(3, 4, [changed]);
  dismissAway();
  assert.equal(next.nextDeckChat(rows, null)?.id, "next-up");
});
