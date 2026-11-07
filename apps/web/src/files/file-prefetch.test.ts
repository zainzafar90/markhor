import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import { createPrefetcher, PREFETCH_GC_MS } from "./file-prefetch.ts";

function options(name: string, run: () => Promise<string>) {
  return { queryKey: ["file", name], queryFn: run };
}

test("a cached file is not fetched again", async () => {
  const client = new QueryClient();
  const prefetch = createPrefetcher(client);
  let reads = 0;
  const read = async () => {
    reads += 1;

    return "text";
  };

  prefetch(options("a", read));
  await client.getQueryCache().find({ queryKey: ["file", "a"] })?.promise;
  prefetch(options("a", read));
  assert.equal(reads, 1);
});

test("prefetched files that are never opened are kept for 30 seconds", () => {
  const client = new QueryClient();
  const prefetch = createPrefetcher(client);

  prefetch(options("a", async () => "text"));
  assert.equal(client.getQueryCache().find({ queryKey: ["file", "a"] })?.gcTime, PREFETCH_GC_MS);
  assert.equal(PREFETCH_GC_MS, 30_000);
});

test("a newer hover cancels the older unopened read", async () => {
  const client = new QueryClient();
  const prefetch = createPrefetcher(client);
  const release: Array<() => void> = [];
  const slow = () => new Promise<string>((resolve) => release.push(() => resolve("late")));

  prefetch(options("a", slow));
  prefetch(options("b", slow));
  await Promise.resolve();

  const older = client.getQueryCache().find({ queryKey: ["file", "a"] });

  assert.equal(older?.state.fetchStatus, "idle");
  assert.equal(
    client.getQueryCache().find({ queryKey: ["file", "b"] })?.state.fetchStatus,
    "fetching",
  );
  release.forEach((each) => each());
});
