import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { QueryClient, QueryObserver } from "@tanstack/react-query";

import { readModelsReply, type AgentModels } from "../contract/agent/model-list-contract.ts";
import { createHttpApi } from "../api/http-api.ts";
import { LIST_FRESH_MS, listFolder, modelListKey, refreshModelList } from "./model-list-queries.ts";

const KEY = modelListKey("vps", "codex");

const FIXTURE = new URL("../../../../crates/contract/fixtures/reply-models.json", import.meta.url);

const AGENTS = readModelsReply(JSON.parse(readFileSync(FIXTURE, "utf8"))).agents;

function agent(harness: string): AgentModels {
  const found = AGENTS.find((each) => each.harness === harness);

  assert.ok(found, harness);
  return found;
}

/* the server's real 200 replies */
const LISTED = agent("claude");
const CACHED_WITH_PROBLEM = agent("codex");
const UNKNOWN = agent("opencode");

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

type Answer = AgentModels | "throw";

function rig(answers: Answer[]) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const calls = { count: 0 };
  const observer = new QueryObserver<AgentModels>(client, {
    queryKey: KEY,
    queryFn: async () => {
      const answer = answers[calls.count] ?? LISTED;

      calls.count += 1;

      if (answer === "throw" || answer === undefined) {
        throw new Error("probe failed");
      }

      return answer;
    },
    staleTime: LIST_FRESH_MS,
  });
  const stop = observer.subscribe(() => undefined);

  return { client, calls, stop };
}

test("reopening after a failed list asks again with the same key", async () => {
  const { client, calls, stop } = rig(["throw", LISTED]);

  await tick();
  assert.equal(client.getQueryState(KEY)?.status, "error");
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 2);
  assert.deepEqual(client.getQueryData(KEY), LISTED);
  stop();
});

test("reopening after a 200 with no models and a problem asks again", async () => {
  const { client, calls, stop } = rig([UNKNOWN, LISTED]);

  await tick();
  assert.equal(client.getQueryState(KEY)?.status, "success");
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 2);
  assert.deepEqual(client.getQueryData(KEY), LISTED);
  stop();
});

test("a cached list with a problem retries on open and stays if that throws", async () => {
  const { client, calls, stop } = rig([CACHED_WITH_PROBLEM, "throw"]);

  await tick();
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 2);
  assert.deepEqual(client.getQueryData(KEY), CACHED_WITH_PROBLEM, "the usable list is kept");
  stop();
});

test("reopening a fresh list asks nothing", async () => {
  const { client, calls, stop } = rig([LISTED]);

  await tick();
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 1);
  stop();
});

test("reopening a list older than the server's cache refreshes it", async () => {
  const { client, calls, stop } = rig([LISTED, UNKNOWN]);

  await tick();
  client.setQueryData(KEY, LISTED, { updatedAt: Date.now() - LIST_FRESH_MS - 1 });
  refreshModelList(client, KEY);
  await tick();
  assert.equal(calls.count, 2);
  stop();
});

test("a palette open after remount refetches a failed list while still disabled", async () => {
  const { client, calls, stop } = rig([UNKNOWN, LISTED]);

  await tick();
  stop();

  const remounted = new QueryObserver<AgentModels>(client, {
    queryKey: KEY,
    queryFn: async () => {
      calls.count += 1;
      return LISTED;
    },
    staleTime: LIST_FRESH_MS,
    enabled: false,
  });
  const unsubscribe = remounted.subscribe(() => undefined);

  refreshModelList(client, KEY);
  remounted.setOptions({ ...remounted.options, enabled: true });
  await tick();
  assert.equal(calls.count, 2);
  assert.deepEqual(client.getQueryData(KEY), LISTED);
  unsubscribe();
});

test("a list never asked for stays unasked", () => {
  const client = new QueryClient();

  refreshModelList(client, KEY);
  assert.equal(client.getQueryState(KEY), undefined);
});

const PROJECT = "0195d1c6-3b3a-7c12-9f00-0000000000aa";

test("only an OpenCode list is asked per project folder", () => {
  assert.equal(listFolder("opencode", PROJECT), PROJECT);
  assert.equal(listFolder("opencode", null), null);
  assert.equal(listFolder("claude", PROJECT), null);
});

test("lists of two projects never share a cache key", () => {
  const home = modelListKey("vps", "opencode");
  const first = modelListKey("vps", "opencode", null, PROJECT);
  const second = modelListKey("vps", "opencode", null, "other");

  assert.deepEqual(modelListKey("vps", "opencode", null, null), home);
  assert.notDeepEqual(first, home);
  assert.notDeepEqual(first, second);
});

test("the models request carries the project only when one is given", async () => {
  const paths: string[] = [];
  const api = createHttpApi({
    baseUrl: "http://127.0.0.1:7420",
    token: () => "t",
    fetch: async (url) => {
      paths.push(new URL(String(url)).search);

      return new Response("{}", { status: 200 });
    },
  });

  await api.listModels("opencode", null, PROJECT);
  await api.listModels("opencode");

  assert.deepEqual(paths, [`?harness=opencode&project=${PROJECT}`, "?harness=opencode"]);
});
