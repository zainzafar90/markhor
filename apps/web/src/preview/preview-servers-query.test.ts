import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import { createAppSession } from "../app/app-session.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { manualClock, memoryStorage } from "../send/send-test-kit.ts";
import { previewServersQuery } from "./preview-queries.ts";

function setup() {
  let scans = 0;
  let failed = false;
  let servers: { port: number; label: string }[] = [];
  const session = createAppSession({
    environment: { key: "paired", label: "Paired", current: false },
    api: {
      ...createMockApi({ stepDelayMs: 1 }),
      listPreviewServers: async () => {
        scans += 1;

        if (failed) {
          return { kind: "unknown", reason: "offline" };
        }

        return {
          kind: "ok",
          status: 200,
          value: { environment_id: "paired", gateway: "ready", servers },
        };
      },
    },
    storage: memoryStorage(),
    clock: manualClock(),
    onConversationsChanged() {},
    onUnauthorized() {},
  });
  const client = new QueryClient();
  const options = previewServersQuery(session, "chat");

  return {
    client,
    options,
    scans: () => scans,
    fail: (next: boolean) => {
      failed = next;
    },
    found: () => {
      servers = [{ port: 5173, label: "vite" }];
    },
  };
}

test("preview badges share one scan and back off after three consecutive empty scans", async () => {
  const { client, options, scans, found } = setup();
  const first = new QueryObserver(client, options);
  const second = new QueryObserver(client, options);
  const stopFirst = first.subscribe(() => {});
  const stopSecond = second.subscribe(() => {});

  try {
    await first.refetch();
    assert.equal(scans(), 1);

    const query = client
      .getQueryCache()
      .find<Awaited<ReturnType<typeof options.queryFn>>>({ queryKey: options.queryKey });

    assert.ok(query);
    assert.equal(typeof options.refetchInterval, "function");

    if (typeof options.refetchInterval !== "function") {
      throw new Error("preview interval does not track empty scans");
    }

    assert.equal(options.refetchInterval(query), 15_000);
    await first.refetch();
    assert.equal(options.refetchInterval(query), 15_000);
    await second.refetch();
    assert.equal(options.refetchInterval(query), 60_000);
    found();
    await second.refetch();
    assert.equal(options.refetchInterval(query), 15_000);
    assert.equal(first.getCurrentResult().data?.servers[0]?.port, 5173);
  } finally {
    stopFirst();
    stopSecond();
    client.clear();
  }
});

test("preview scan errors break the empty streak and stay errors", async () => {
  const { client, options, fail } = setup();

  try {
    await client.fetchQuery({ ...options, staleTime: 0 });
    await client.fetchQuery({ ...options, staleTime: 0 });
    fail(true);
    await assert.rejects(
      client.fetchQuery({ ...options, staleTime: 0 }),
      /No reply from this server/,
    );

    const query = client
      .getQueryCache()
      .find<Awaited<ReturnType<typeof options.queryFn>>>({ queryKey: options.queryKey });

    assert.ok(query);
    assert.equal(query.state.status, "error");
    assert.equal(options.refetchInterval(query), 15_000);
    fail(false);
    await client.fetchQuery({ ...options, staleTime: 0 });
    assert.equal(options.refetchInterval(query), 15_000);
    assert.equal(query.state.data?.emptyScans, 1);
  } finally {
    client.clear();
  }
});
