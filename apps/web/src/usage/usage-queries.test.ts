import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import type { SummaryRange } from "../contract/agent/usage-summary-contract.ts";
import { sameServerPlaceholder, usageSummaryKey } from "./usage-queries.ts";

function options(envKey: string, range: SummaryRange, answer: Promise<string>) {
  return {
    queryKey: usageSummaryKey(envKey, range),
    queryFn: () => answer,
    placeholderData: sameServerPlaceholder<string>(envKey),
  };
}

async function settled(observer: QueryObserver<string>): Promise<void> {
  while (observer.getCurrentResult().isFetching) {
    await new Promise((resolve) => setTimeout(resolve, 1));
  }
}

test("switching servers never shows the old server's usage meanwhile", async () => {
  const client = new QueryClient();
  const never = new Promise<string>(() => {});
  const observer = new QueryObserver<string>(client, options("a", "week", Promise.resolve("A")));
  const stop = observer.subscribe(() => {});

  await settled(observer);
  assert.equal(observer.getCurrentResult().data, "A");

  observer.setOptions(options("b", "week", never));
  assert.equal(observer.getCurrentResult().data, undefined);
  assert.equal(observer.getCurrentResult().isPending, true);

  stop();
  client.clear();
});

test("changing the period on one server keeps its table while loading", async () => {
  const client = new QueryClient();
  const never = new Promise<string>(() => {});
  const observer = new QueryObserver<string>(client, options("a", "week", Promise.resolve("A")));
  const stop = observer.subscribe(() => {});

  await settled(observer);
  observer.setOptions(options("a", "day", never));
  assert.equal(observer.getCurrentResult().data, "A");
  assert.equal(observer.getCurrentResult().isPlaceholderData, true);

  stop();
  client.clear();
});
