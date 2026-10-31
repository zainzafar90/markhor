import assert from "node:assert/strict";
import { test } from "node:test";

import { readSearchResults } from "../contract/conversation/search-contract.ts";
import { createMockApi } from "./mock-api.ts";
import { seedConversation } from "./mock-seed.ts";

function seeded(): { api: ReturnType<typeof createMockApi>; older: string; newer: string } {
  const api = createMockApi({ stepDelayMs: 1 });
  const older = seedConversation(api, "Older", [
    { prompt: "Why is the Queue test flaky?", reply: "A race in the queue drain.", tool: true },
  ]);
  const newer = seedConversation(api, "Newer", [
    { prompt: "Another flaky QUEUE report", reply: "Same root cause, " + "x".repeat(400) },
  ]);

  const conversation = api.server.journal.conversations.get(newer);
  assert.ok(conversation);
  conversation.lastActivityAt = "2099-01-01T00:00:00Z";

  return { api, older, newer };
}

test("search matches every word case-insensitively, newest first", async () => {
  const { api, older, newer } = seeded();
  const result = await api.search("  queue FLAKY ");

  assert.ok(result.kind === "ok");
  assert.equal(result.value.query, "queue FLAKY");
  assert.deepEqual(
    result.value.hits.map((hit) => [hit.conversation_id, hit.kind]),
    [
      [newer, "user_text"],
      [older, "user_text"],
    ],
  );
  assert.ok(readSearchResults(JSON.parse(JSON.stringify(result.value))));
});

test("search covers assistant text and tool previews, scoped by conversation", async () => {
  const { api, older } = seeded();
  const tool = await api.search("src/queue.ts", older);
  const reply = await api.search("race", older, 1);

  assert.ok(tool.kind === "ok" && reply.kind === "ok");
  assert.equal(tool.value.hits[0]?.kind, "tool");
  assert.equal(reply.value.hits.length, 1);
  assert.equal(reply.value.hits[0]?.kind, "assistant_text");
});

test("snippets stay within 200 characters", async () => {
  const { api } = seeded();
  const result = await api.search("cause");

  assert.ok(result.kind === "ok");
  assert.ok(result.value.hits.length > 0);
  assert.ok(result.value.hits.every((hit) => [...hit.snippet].length <= 200));
  assert.ok(result.value.hits[0]?.snippet.includes("cause"));
});

test("search rejects bad q and limit with 400, unknown scope with 404", async () => {
  const { api } = seeded();
  const cases = [
    await api.search("   "),
    await api.search("x".repeat(201)),
    await api.search("queue", undefined, 0),
    await api.search("queue", undefined, 51),
  ];

  for (const result of cases) {
    assert.ok(result.kind === "rejected");
    assert.equal(result.status, 400);
    assert.equal(result.error.error, "invalid");
  }

  assert.equal((await api.search("é".repeat(200), undefined, 50)).kind, "ok");

  const missing = await api.search("queue", "01920000-0000-7000-8000-00000000ffff");
  assert.ok(missing.kind === "rejected" && missing.status === 404);
});
