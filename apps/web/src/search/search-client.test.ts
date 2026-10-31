import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { SearchResults } from "../contract/conversation/search-contract.ts";
import { createSearchClient, SEARCH_DEBOUNCE_MS, type SearchClient } from "./search-client.ts";

const ENVIRONMENT = "01920000-0000-7000-8000-00000000e001";

type Call = { q: string; resolve(result: ApiResult<SearchResults>): void };

function found(q: string, snippet: string): ApiResult<SearchResults> {
  const hit = {
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    block_id: "txt:x:0",
    ordinal: 1,
    kind: "assistant_text" as const,
    snippet,
  };

  return { kind: "ok", status: 200, value: { environment_id: ENVIRONMENT, query: q, hits: [hit] } };
}

function harness(): {
  client: SearchClient;
  calls: Call[];
  tick(ms: number): void;
  unauthorized: () => number;
} {
  const calls: Call[] = [];
  let now = 0;
  let timers: Array<{ at: number; run: () => void; handle: number }> = [];
  let nextHandle = 1;
  let unauthorized = 0;

  const client = createSearchClient({
    search: (q) => new Promise((resolve) => calls.push({ q, resolve })),
    timers: {
      setTimeout: (run, ms) => {
        timers.push({ at: now + ms, run, handle: nextHandle });
        return nextHandle++;
      },
      clearTimeout: (handle) => {
        timers = timers.filter((timer) => timer.handle !== handle);
      },
    },
    onUnauthorized: () => {
      unauthorized += 1;
    },
  });

  function tick(ms: number): void {
    now += ms;

    const due = timers.filter((timer) => timer.at <= now);

    timers = timers.filter((timer) => timer.at > now);
    due.forEach((timer) => timer.run());
  }

  return { client, calls, tick, unauthorized: () => unauthorized };
}

const settle = (): Promise<void> => new Promise((resolve) => setImmediate(resolve));

test("typing is debounced: one request after 200 ms of quiet", () => {
  const { client, calls, tick } = harness();

  client.update("f");
  tick(100);
  client.update("fl");
  tick(100);
  client.update("fla");
  tick(SEARCH_DEBOUNCE_MS - 1);
  assert.equal(calls.length, 0);
  assert.deepEqual(client.state(), { kind: "loading", query: "fla" });

  tick(1);
  assert.deepEqual(
    calls.map((call) => call.q),
    ["fla"],
  );
});

test("a late reply for an older query is dropped", async () => {
  const { client, calls, tick } = harness();

  client.update("old");
  tick(SEARCH_DEBOUNCE_MS);
  client.update("new");
  tick(SEARCH_DEBOUNCE_MS);

  calls[1]?.resolve(found("new", "new hit"));
  await settle();
  calls[0]?.resolve(found("old", "old hit"));
  await settle();

  const state = client.state();
  assert.ok(state.kind === "results");
  assert.equal(state.query, "new");
  assert.equal(state.hits[0]?.snippet, "new hit");
});

test("clearing the box drops the in-flight reply and goes idle", async () => {
  const { client, calls, tick } = harness();

  client.update("queue");
  tick(SEARCH_DEBOUNCE_MS);
  client.update("   ");
  calls[0]?.resolve(found("queue", "late"));
  await settle();

  assert.deepEqual(client.state(), { kind: "idle" });
});

test("a 400 is shown as an invalid query, not a failure", async () => {
  const { client, calls, tick, unauthorized } = harness();

  client.update("x".repeat(201));
  tick(SEARCH_DEBOUNCE_MS);
  calls[0]?.resolve({
    kind: "rejected",
    status: 400,
    error: {
      environment_id: ENVIRONMENT,
      error: "invalid",
      message: "q must be 1 to 200 characters",
    },
    retryAfterMs: null,
  });
  await settle();

  assert.deepEqual(client.state(), {
    kind: "invalid",
    query: "x".repeat(201),
    message: "q must be 1 to 200 characters",
  });
  assert.equal(unauthorized(), 0);
});

test("a network failure can be retried with the same query", async () => {
  const { client, calls, tick } = harness();

  client.update("queue");
  tick(SEARCH_DEBOUNCE_MS);
  calls[0]?.resolve({ kind: "unknown", reason: "request timed out" });
  await settle();
  assert.equal(client.state().kind, "failed");

  client.retry();
  tick(SEARCH_DEBOUNCE_MS);
  assert.equal(calls[1]?.q, "queue");
});
