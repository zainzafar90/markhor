import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import type { ChatUsageReply } from "../contract/agent/usage-summary-contract.ts";
import { chatUsageView } from "./chat-usage-row-model.ts";

const REPLY: ChatUsageReply = {
  environment_id: "e",
  conversation_id: "c1",
  runs: 0,
  unknown_runs: 0,
  partial_runs: 0,
  counts: null,
  context: null,
  mcp_servers: [],
};

async function settled(observer: QueryObserver<ChatUsageReply>): Promise<void> {
  while (observer.getCurrentResult().isFetching) {
    await new Promise((resolve) => setTimeout(resolve, 1));
  }
}

test("a failed refresh keeps the cached count but shows it as stale with the error", async () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  let fail = false;
  const observer = new QueryObserver<ChatUsageReply>(client, {
    queryKey: ["chat-usage", "c1"],
    queryFn: () => (fail ? Promise.reject(new Error("request timed out")) : Promise.resolve(REPLY)),
  });
  const stop = observer.subscribe(() => {});

  await settled(observer);
  assert.deepEqual(chatUsageView(observer.getCurrentResult()), {
    kind: "value",
    cell: { text: "No runs yet", exact: "No run has started in this chat" },
    stale: null,
  });

  fail = true;
  await client.invalidateQueries({ queryKey: ["chat-usage"] });
  await settled(observer);

  const view = chatUsageView(observer.getCurrentResult());

  assert.equal(view.kind, "value");
  assert.ok(view.kind === "value" && view.cell.text === "No runs yet");
  assert.ok(view.kind === "value" && view.stale?.failed === true);
  assert.match(view.kind === "value" ? (view.stale?.text ?? "") : "", /request timed out/);

  stop();
  client.clear();
});

test("an offline refresh keeps the cached count and says it waits", () => {
  const view = chatUsageView({
    data: REPLY,
    dataUpdatedAt: Date.parse("2026-10-25T09:00:00Z"),
    error: null,
    isError: false,
    isFetching: false,
    isPaused: true,
    isPlaceholderData: false,
  });

  assert.ok(view.kind === "value" && view.stale?.failed === false);
  assert.match(view.kind === "value" ? (view.stale?.text ?? "") : "", /^Offline/);
});

test("nothing cached: an error is a failure, a pause is waiting, otherwise counting", () => {
  const idle = {
    data: undefined,
    dataUpdatedAt: 0,
    error: null,
    isError: false,
    isFetching: true,
    isPaused: false,
    isPlaceholderData: false,
  };

  assert.deepEqual(chatUsageView({ ...idle, isError: true, error: new Error("boom") }), {
    kind: "failed",
    message: "boom",
  });
  assert.deepEqual(chatUsageView({ ...idle, isPaused: true }), {
    kind: "waiting",
    text: "Waits for the connection",
  });
  assert.deepEqual(chatUsageView(idle), { kind: "waiting", text: "Counting…" });
});
