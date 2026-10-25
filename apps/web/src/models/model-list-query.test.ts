import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import { LIST_FRESH_MS, modelListKey, refreshModelList } from "./model-list-query.ts";

const KEY = modelListKey("vps", "codex");

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

function rig(answers: ("fail" | "ok")[]) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const calls = { count: 0 };
  const observer = new QueryObserver<string>(client, {
    queryKey: KEY,
    queryFn: async () => {
      const answer = answers[calls.count] ?? "ok";

      calls.count += 1;

      if (answer === "fail") {
        throw new Error("probe failed");
      }

      return `list ${calls.count}`;
    },
    staleTime: LIST_FRESH_MS,
  });
  const stop = observer.subscribe(() => undefined);

  return { client, calls, stop };
}

test("reopening after a failed list asks again with the same key", async () => {
  const { client, calls, stop } = rig(["fail", "ok"]);

  await tick();
  assert.equal(client.getQueryState(KEY)?.status, "error");
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 2);
  assert.equal(client.getQueryData(KEY), "list 2");
  stop();
});

test("reopening a fresh list asks nothing", async () => {
  const { client, calls, stop } = rig(["ok"]);

  await tick();
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 1);
  stop();
});

test("reopening a list older than the server's cache refreshes it", async () => {
  const { client, calls, stop } = rig(["ok", "ok"]);

  await tick();
  client.setQueryData(KEY, "old", { updatedAt: Date.now() - LIST_FRESH_MS - 1 });
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 2);
  assert.equal(client.getQueryData(KEY), "list 2");
  stop();
});

test("a list never asked for stays unasked", () => {
  const client = new QueryClient();

  refreshModelList(client, KEY);
  assert.equal(client.getQueryState(KEY), undefined);
});
