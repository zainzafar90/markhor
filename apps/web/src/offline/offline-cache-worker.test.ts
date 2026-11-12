import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeBrowser } from "./offline-cache-fake.ts";
import {
  A,
  B,
  C,
  cacheOf,
  deploy,
  expected,
  load,
  network,
  offlineReload,
  startWorker,
  update,
} from "./offline-worker-harness.ts";

test("one failing file fails the install and keeps the old worker and cache", async () => {
  const net = network(A);
  const named = fakeBrowser(net);
  const workerA = await update(A);

  deploy(net, B);
  net.failing.add("/assets/index-b.js");

  const workerB = await startWorker(B);

  await assert.rejects(workerB.fire("install"));
  assert.equal(workerB.skipped, 0);
  assert.ok(named.has(cacheOf(A)));
  assert.ok(!named.has(cacheOf(B)), "a failed install drops its partial cache");

  net.online = false;
  assert.deepEqual(await offlineReload(workerA, A), expected(A));
});

test("A, B, offline, C, offline: each reload gets one complete build", async () => {
  const net = network(A);
  const named = fakeBrowser(net);

  await update(A);
  deploy(net, B);

  const workerB = await update(B);

  assert.equal(workerB.skipped, 1);
  assert.deepEqual([...named.keys()], [cacheOf(B)]);

  net.online = false;
  assert.deepEqual(await offlineReload(workerB, B), expected(B));

  net.online = true;
  deploy(net, C);

  const workerC = await update(C);

  net.online = false;
  assert.deepEqual(await offlineReload(workerC, C), expected(C));
  assert.deepEqual([...named.keys()], [cacheOf(C)]);
});

test("a lazy chunk never loaded online still loads offline after an update", async () => {
  const net = network(A);

  fakeBrowser(net);
  await update(A);
  deploy(net, B);

  const workerB = await update(B);

  net.online = false;
  assert.equal(await load(workerB, "/assets/lazy-1.js"), "asset:/assets/lazy-1.js");
});

test("an update downloads only unhashed and changed files", async () => {
  const net = network(A);

  fakeBrowser(net);
  await update(A);
  deploy(net, B);
  net.fetched = [];
  await update(B);

  assert.deepEqual(net.fetched.toSorted(), ["/", "/assets/index-b.js", "/favicon.svg"]);
});

test("an install while offline fails and the active build keeps serving", async () => {
  const net = network(A);

  fakeBrowser(net);

  const workerA = await update(A);

  net.online = false;

  const workerB = await startWorker(B);

  await assert.rejects(workerB.fire("install"));
  assert.deepEqual(await offlineReload(workerA, A), expected(A));
});
