import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import { prPatchKey } from "../../environments/env-query-keys.ts";
import { retryFailedPatches } from "./pr-patch-retry.ts";

const HEAD = "a".repeat(40);

function watch(
  client: QueryClient,
  key: readonly unknown[],
  data: unknown,
  counter: { n: number },
) {
  client.setQueryData(key, data);

  return new QueryObserver(client, {
    queryKey: key,
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: () => {
      counter.n += 1;

      return { kind: "ok" };
    },
  }).subscribe(() => undefined);
}

const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 10));

test("Reload reads a patch again when its last read failed, though the head did not move", async () => {
  const client = new QueryClient();
  const counter = { n: 0 };
  const stop = watch(client, prPatchKey("vps", "p", 12, HEAD, "a.ts"), { kind: "failed" }, counter);

  await settle();
  await retryFailedPatches(client, "vps", "p", 12);

  assert.equal(counter.n, 1);
  stop();
});

test("Reload leaves a patch that loaded alone, so it is not fetched twice for one head", async () => {
  const client = new QueryClient();
  const counter = { n: 0 };
  const stop = watch(client, prPatchKey("vps", "p", 12, HEAD, "b.ts"), { kind: "ok" }, counter);

  await settle();
  await retryFailedPatches(client, "vps", "p", 12);

  assert.equal(counter.n, 0);
  stop();
});

test("another PR's failed patch is not retried by this PR's Reload", async () => {
  const client = new QueryClient();
  const counter = { n: 0 };
  const stop = watch(client, prPatchKey("vps", "p", 13, HEAD, "a.ts"), { kind: "failed" }, counter);

  await settle();
  await retryFailedPatches(client, "vps", "p", 12);

  assert.equal(counter.n, 0);
  stop();
});
