import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeBrowser } from "./offline-cache-fake.ts";
import {
  A,
  B,
  C,
  type Build,
  cacheOf,
  deploy,
  expected,
  network,
  offlineReload,
  startWorker,
  update,
} from "./offline-worker-harness.ts";

/* a skewed clock sorts the newer build first */
const SKEWED_C: Build = { ...C, name: "0-c" };

test("an older worker activating after a newer install keeps a complete cache", async () => {
  const net = network(A);
  const named = fakeBrowser(net);

  await update(A);
  deploy(net, B);

  const workerB = await startWorker(B);

  await workerB.fire("install");
  deploy(net, SKEWED_C);

  const workerC = await startWorker(SKEWED_C);

  await workerC.fire("install");
  await workerB.fire("activate");
  await workerC.fire("activate");

  assert.ok(named.has(cacheOf(B)) || named.has(cacheOf(SKEWED_C)));

  net.online = false;

  const reload = await offlineReload(workerC, B);

  assert.deepEqual(reload, expected(B));
});

test("an older worker activating mid-install leaves the newer install failed, not cacheless", async () => {
  const net = network(A);
  const named = fakeBrowser(net);

  await update(A);
  deploy(net, B);

  const workerB = await startWorker(B);

  await workerB.fire("install");
  deploy(net, SKEWED_C);

  const workerC = await startWorker(SKEWED_C);
  const installingC = workerC.fire("install");

  await workerB.fire("activate");
  await assert.rejects(installingC);
  assert.equal(workerC.skipped, 0);
  assert.deepEqual([...named.keys()], [cacheOf(B)]);

  net.online = false;
  assert.deepEqual(await offlineReload(workerB, B), expected(B));
});
