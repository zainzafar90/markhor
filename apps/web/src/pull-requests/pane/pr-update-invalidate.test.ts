import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import type { PrUpdated } from "../../contract/git/pull-request-facts-contract.ts";
import {
  prChecksKey,
  prDetailKey,
  prDraftsKey,
  prListKey,
} from "../../environments/env-query-keys.ts";
import { invalidatePrUpdate, prUpdateMatches } from "./pr-update-invalidate.ts";

const UPDATE: PrUpdated = { repo: "z/r", number: 12, head: null, parts: ["checks"] };

const only = (parts: PrUpdated["parts"]): PrUpdated => ({ ...UPDATE, parts });

function detailData(repo: string): unknown {
  return { kind: "ok", detail: { header: { repo } } };
}

function watch(client: QueryClient, key: readonly unknown[], counter: { reads: number }) {
  const observer = new QueryObserver(client, {
    queryKey: key,
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: () => {
      counter.reads += 1;

      return "read";
    },
  });

  return observer.subscribe(() => undefined);
}

const settle = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 10));

test("an update to PR 12 matches its detail and the lists, not PR 13", () => {
  assert.equal(prUpdateMatches(prDetailKey("vps", "p", 12), undefined, "vps", UPDATE), true);
  assert.equal(prUpdateMatches(prListKey("vps", "p"), undefined, "vps", UPDATE), true);
  assert.equal(prUpdateMatches(prDetailKey("vps", "p", 13), undefined, "vps", UPDATE), false);
});

test("the detail read carries the checks and drafts have their own writes", () => {
  assert.equal(prUpdateMatches(prChecksKey("vps", "p", 12), undefined, "vps", UPDATE), false);
  assert.equal(prUpdateMatches(prDraftsKey("vps", "p", 12), undefined, "vps", UPDATE), false);
});

test("the lists refresh only when the header or the checks changed", () => {
  const list = prListKey("vps", "p");

  assert.equal(prUpdateMatches(list, undefined, "vps", only(["header"])), true);
  assert.equal(prUpdateMatches(list, undefined, "vps", only(["conversation", "files"])), false);
});

test("a detail read of another repository's PR 12 is left alone", () => {
  const key = prDetailKey("vps", "p", 12);

  assert.equal(prUpdateMatches(key, detailData("other/repo"), "vps", UPDATE), false);
  assert.equal(prUpdateMatches(key, detailData("z/r"), "vps", UPDATE), true);
});

test("another environment's PR reads are left alone", () => {
  assert.equal(prUpdateMatches(prDetailKey("mac", "p", 12), undefined, "vps", UPDATE), false);
});

test("patches are not matched, since a patch never changes for its head", () => {
  const key = ["env", "vps", "pr-patches", "p", 12, "head", "a.ts"];

  assert.equal(prUpdateMatches(key, undefined, "vps", UPDATE), false);
});

test("a hidden page only marks PR 12 stale and runs no read", async () => {
  const client = new QueryClient();
  const counter = { reads: 0 };
  const key = prDetailKey("vps", "p", 12);
  const other = prDetailKey("vps", "p", 13);
  const stop = watch(client, key, counter);
  const stopOther = watch(client, other, counter);

  await settle();

  const before = counter.reads;

  await invalidatePrUpdate(client, "vps", UPDATE, false);

  assert.equal(counter.reads, before);
  assert.equal(client.getQueryState(key)?.isInvalidated, true);
  assert.equal(client.getQueryState(other)?.isInvalidated, false);
  stop();
  stopOther();
});

test("a visible page refetches only the watched queries of PR 12", async () => {
  const client = new QueryClient();
  const counter = { reads: 0 };
  const stop = watch(client, prDetailKey("vps", "p", 12), counter);
  const stopOther = watch(client, prDetailKey("vps", "p", 13), counter);

  await settle();

  const before = counter.reads;

  await invalidatePrUpdate(client, "vps", UPDATE, true);

  assert.equal(counter.reads, before + 1);
  stop();
  stopOther();
});
