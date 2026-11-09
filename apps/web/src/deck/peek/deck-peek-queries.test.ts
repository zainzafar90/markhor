import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import type { ApiResult } from "../../api/api-result.ts";
import type { BlockPage } from "../../contract/run/block-contract.ts";
import { chat, env, NOW } from "../../conversations/sidebar-groups-fixture.ts";
import { summaryRows } from "../../conversations/sidebar-chat-rows.ts";
import { MAX_PEEK_PAGES, peekQuery, peekRefreshDelay } from "./deck-peek-queries.ts";

const row = summaryRows(env({ chats: [chat("a", null, new Date(NOW).toISOString())] }), NOW)[0]!;
const page: BlockPage = {
  environment_id: "env",
  journal_generation: 1,
  seq: 1,
  next_before: null,
  blocks: [
    {
      block_id: "u",
      ordinal: 1,
      command_id: null,
      run_id: null,
      kind: "user_text",
      text: "Hello",
      status: "completed",
      recovery: null,
    },
    {
      block_id: "a",
      ordinal: 2,
      command_id: null,
      run_id: null,
      kind: "assistant_text",
      text: "Last agent line",
    },
  ],
};

function session(getBlocks: (id: string, before: number | null) => Promise<ApiResult<BlockPage>>) {
  return { api: { getBlocks }, reportUnauthorized() {} };
}

test("activity ticks keep the same chat query and retain the last exchange during refetch", async () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  let pending = false;
  let finish: ((result: ApiResult<BlockPage>) => void) | undefined;
  const source = session(async () => {
    if (!pending) {
      return { kind: "ok", status: 200, value: page };
    }

    return new Promise((resolve) => {
      finish = resolve;
    });
  });
  const options = peekQuery(row, source);
  const observer = new QueryObserver(client, options);
  const stop = observer.subscribe(() => {});

  try {
    await observer.refetch();
    pending = true;
    const refreshing = observer.refetch();
    const changed = peekQuery({ ...row, lastActivityAt: new Date(NOW + 1).toISOString() }, source);

    observer.setOptions(changed);
    assert.deepEqual(changed.queryKey, options.queryKey);
    assert.equal(observer.getCurrentResult().data?.exchange.agent, "Last agent line");
    assert.equal(observer.getCurrentResult().isPending, false);
    assert.equal(observer.getCurrentResult().isFetching, true);
    finish?.({ kind: "ok", status: 200, value: page });
    await refreshing;
    assert.equal(client.getQueryCache().getAll().length, 1);

    observer.setOptions(peekQuery({ ...row, id: "another" }, source));
    assert.equal(observer.getCurrentResult().data, undefined);
  } finally {
    stop();
    client.clear();
  }
});

test("peek activity refresh waits two seconds and run end refreshes immediately", () => {
  const running = { ...row, status: "running" as const };
  const tick = { ...running, lastActivityAt: new Date(NOW + 1).toISOString() };

  assert.equal(peekRefreshDelay(running, tick), 2_000);
  assert.equal(peekRefreshDelay(tick, tick), null);
  assert.equal(peekRefreshDelay(tick, { ...tick, status: "idle" }), 0);
  assert.equal(peekRefreshDelay(tick, { ...tick, id: "other" }), null);
  assert.equal(peekRefreshDelay(tick, { ...tick, envKey: "other" }), null);
});

test("peek and Wall find the last agent reply beyond a page of tools", async () => {
  const before: (number | null)[] = [];
  const source = session(async (id, cursor) => {
    assert.equal(id, row.id);
    before.push(cursor);

    return {
      kind: "ok",
      status: 200,
      value: cursor === null ? { ...page, blocks: [], next_before: 100 } : page,
    };
  });
  const client = new QueryClient();

  try {
    const data = await client.fetchQuery(peekQuery(row, source));

    assert.equal(data.exchange.agent, "Last agent line");
    assert.equal(data.exchange.user, "Hello");
    assert.deepEqual(before, [null, 100]);
  } finally {
    client.clear();
  }
});

test("a chat with no agent reply reads a bounded number of pages", async () => {
  let reads = 0;
  const source = session(async (_id, cursor) => {
    reads += 1;

    return {
      kind: "ok",
      status: 200,
      value: { ...page, blocks: [], next_before: (cursor ?? 1_000) - 1 },
    };
  });
  const client = new QueryClient();

  try {
    const data = await client.fetchQuery(peekQuery(row, source));

    assert.deepEqual(data.exchange, { user: null, agent: null });
    assert.equal(reads, MAX_PEEK_PAGES);
  } finally {
    client.clear();
  }
});

test("a failed background refresh preserves the cached reply", async () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  let failed = false;
  const source = session(async () => {
    if (failed) {
      return { kind: "unknown", reason: "offline" };
    }

    return { kind: "ok", status: 200, value: page };
  });
  const observer = new QueryObserver(client, peekQuery(row, source));
  const stop = observer.subscribe(() => {});

  try {
    await observer.refetch();
    failed = true;
    await observer.refetch();

    assert.equal(observer.getCurrentResult().isError, true);
    assert.equal(observer.getCurrentResult().data?.exchange.agent, "Last agent line");
  } finally {
    stop();
    client.clear();
  }
});
