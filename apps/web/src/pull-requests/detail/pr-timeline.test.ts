import assert from "node:assert/strict";
import { test } from "node:test";

import type {
  PrComment,
  PrConversation,
  PrReview,
  PrThread,
} from "../../contract/git/pull-request-conversation-contract.ts";
import { buildTimeline } from "./pr-timeline.ts";

function comment(id: string, at: string, over: Partial<PrComment> = {}): PrComment {
  return {
    id,
    author: "reviewer",
    bot: false,
    body: id,
    body_cut: false,
    created_at: at,
    url: null,
    reactions: [],
    ...over,
  };
}

function thread(id: string, at: string, over: Partial<PrThread> = {}): PrThread {
  return {
    id,
    path: "a.ts",
    line: 1,
    start_line: null,
    side: "right",
    outdated: false,
    resolved: false,
    can_resolve: true,
    comments: [comment(`${id}-c`, at)],
    comments_cut: { shown: 1, total: 1 },
    ...over,
  };
}

function conversation(over: Partial<PrConversation>): PrConversation {
  const cut = { shown: 0, total: 0 };

  return {
    body_reactions: [],
    comments: [],
    comments_cut: cut,
    reviews: [],
    reviews_cut: cut,
    threads: [],
    threads_cut: cut,
    ...over,
  };
}

test("comments, reviews and threads interleave by time", () => {
  const review: PrReview = {
    id: "r1",
    author: "reviewer",
    bot: false,
    verdict: "approved",
    body: "",
    body_cut: false,
    submitted_at: "2026-10-26T08:20:00Z",
    reactions: [],
  };
  const items = buildTimeline(
    conversation({
      comments: [comment("c2", "2026-10-26T08:30:00Z"), comment("c1", "2026-10-26T08:10:00Z")],
      reviews: [review],
      threads: [thread("t1", "2026-10-26T08:25:00Z")],
    }),
  );

  assert.deepEqual(
    items.map((item) => item.kind),
    ["comment", "review", "thread", "comment"],
  );
});

test("bot comments fold into one row that counts them", () => {
  const bots = [
    comment("b1", "2026-10-26T08:11:00Z", { bot: true }),
    comment("b2", "2026-10-26T08:12:00Z", { bot: true }),
  ];
  const items = buildTimeline(
    conversation({ comments: [comment("c1", "2026-10-26T08:10:00Z"), ...bots] }),
  );

  assert.equal(items.length, 2);
  assert.deepEqual(items[1], { kind: "bots", comments: bots });
});

test("resolved threads fold into one row after the open ones", () => {
  const items = buildTimeline(
    conversation({
      threads: [
        thread("done", "2026-10-26T08:00:00Z", { resolved: true }),
        thread("open", "2026-10-26T08:05:00Z"),
      ],
    }),
  );

  assert.deepEqual(
    items.map((item) => item.kind),
    ["thread", "resolved"],
  );
});

test("an empty conversation has an empty timeline, not a placeholder row", () => {
  assert.deepEqual(buildTimeline(conversation({})), []);
});
