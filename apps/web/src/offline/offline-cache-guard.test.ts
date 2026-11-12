import assert from "node:assert/strict";
import { test } from "node:test";

import { fakeBrowser, htmlResponse } from "./offline-cache-fake.ts";
import {
  A,
  B,
  C,
  cacheOf,
  deploy,
  expected,
  network,
  offlineReload,
  startWorker,
  update,
} from "./offline-worker-harness.ts";

test("an install whose cache was deleted under it fails", async () => {
  const net = network(A);
  const named = fakeBrowser(net);

  net.onFetch = (path) => {
    if (path === "/favicon.svg") {
      named.delete(cacheOf(A));
    }
  };

  const workerA = await startWorker(A);

  await assert.rejects(workerA.fire("install"), /no longer exists/);
  assert.equal(workerA.skipped, 0);
});

test("a deploy mid-install cannot store the shell under a missing chunk name", async () => {
  const net = network(A);
  const named = fakeBrowser(net);

  await update(A);
  deploy(net, C);
  net.spaFallback = true;
  net.files.set("/", `<meta name="markhor-build" content="${B.name}" />`);

  const workerB = await startWorker(B);

  await assert.rejects(workerB.fire("install"), /html/);
  assert.equal(workerB.skipped, 0);
  assert.ok(!named.has(cacheOf(B)));
});

test("a shell from another build fails the install", async () => {
  const net = network(A);

  fakeBrowser(net);
  await update(A);
  deploy(net, B);
  net.files.set("/", `<meta name="markhor-build" content="${C.name}" />`);

  const workerB = await startWorker(B);

  await assert.rejects(workerB.fire("install"), /belongs to another build/);
});

test("an older cache's html under an asset name is downloaded again", async () => {
  const net = network(A);
  const named = fakeBrowser(net);

  named.set("markhor-offline-0-old", new Map([["/assets/lazy-1.js", htmlResponse("<html>")]]));
  net.fetched = [];

  const workerA = await update(A);

  assert.ok(net.fetched.includes("/assets/lazy-1.js"));
  assert.deepEqual([...named.keys()], [cacheOf(A)]);

  net.online = false;
  assert.deepEqual(await offlineReload(workerA, A), expected(A));
});

test("a missing public svg answered with the shell fails the install", async () => {
  const net = network(A);
  const named = fakeBrowser(net);
  const workerA = await update(A);

  deploy(net, B);
  net.spaFallback = true;
  net.files.delete("/favicon.svg");

  const workerB = await startWorker(B);

  await assert.rejects(workerB.fire("install"), /html/);
  assert.equal(workerB.skipped, 0);
  assert.ok(!named.has(cacheOf(B)));

  net.online = false;
  assert.deepEqual(await offlineReload(workerA, A), expected(A));
});

test("reinstalling a complete build never deletes its cache", async () => {
  const net = network(A);
  const named = fakeBrowser(net);

  await update(A);
  net.spaFallback = true;
  net.files.delete("/favicon.svg");

  const again = await startWorker(A);

  await again.fire("install");
  assert.ok(named.has(cacheOf(A)));
});
