import assert from "node:assert/strict";
import { test } from "node:test";

import { buildFiles, fakeBrowser, ORIGIN, type FakeNetwork } from "./offline-cache-fake.ts";

type Build = { name: string; assets: string[] };
type Worker = {
  skipped: number;
  fire(type: string, extra?: object): Promise<Response | undefined>;
};
type WorkerModule = typeof import("./offline-cache-worker.ts");

const A: Build = {
  name: "a1",
  assets: ["/favicon.svg", "/assets/index-a.js", "/assets/lazy-1.js"],
};
const B: Build = {
  name: "b2",
  assets: ["/favicon.svg", "/assets/index-b.js", "/assets/lazy-1.js"],
};
const C: Build = {
  name: "c3",
  assets: ["/favicon.svg", "/assets/index-c.js", "/assets/lazy-1.js"],
};

function network(build: Build): FakeNetwork {
  return {
    files: buildFiles(build.name, build.assets),
    online: true,
    failing: new Set(),
    fetched: [],
  };
}

function deploy(net: FakeNetwork, build: Build): void {
  net.files = buildFiles(build.name, build.assets);
}

/* a query string loads a fresh build */
async function startWorker(build: Build): Promise<Worker> {
  Reflect.set(globalThis, "MARKHOR_BUILD", build.name);
  Reflect.set(globalThis, "MARKHOR_PRECACHE", ["/", ...build.assets]);

  const { listenOffline }: WorkerModule = await import(`./offline-cache-worker.ts?b=${build.name}`);
  const listeners = new Map<string, (event: Event) => void>();
  const worker: Worker = {
    skipped: 0,
    async fire(type, extra = {}) {
      const work: Promise<unknown>[] = [];
      let response: Promise<Response> | undefined;
      const event = Object.assign(new Event(type), extra, {
        waitUntil: (promise: Promise<unknown>) => work.push(promise),
        respondWith: (promise: Promise<Response>) => {
          response = promise;
        },
      });

      listeners.get(type)?.(event);
      await Promise.all(work);
      return response;
    },
  };

  listenOffline({
    location: { origin: ORIGIN },
    skipWaiting: async () => {
      worker.skipped += 1;
    },
    addEventListener: (type, listener) => listeners.set(type, listener),
  });

  return worker;
}

/* install, then activate, as the browser does */
async function update(build: Build): Promise<Worker> {
  const worker = await startWorker(build);

  await worker.fire("install");
  await worker.fire("activate");
  return worker;
}

function pageRequest(path: string): { request: object } {
  const headers = new Headers({ accept: "text/html" });

  return { request: { method: "GET", url: `${ORIGIN}${path}`, mode: "navigate", headers } };
}

async function load(worker: Worker, path: string): Promise<string> {
  const request = !path.startsWith("/chats/")
    ? { request: new Request(`${ORIGIN}${path}`) }
    : pageRequest(path);
  const response = await worker.fire("fetch", request);

  return (await response?.text()) ?? "no response";
}

async function offlineReload(worker: Worker, build: Build): Promise<string[]> {
  return Promise.all(["/chats/1", ...build.assets].map((path) => load(worker, path)));
}

function expected(build: Build): string[] {
  return [`${build.name}:shell`, ...build.assets.map((path) => `asset:${path}`)];
}

test("one failing file fails the install and keeps the old worker and cache", async () => {
  const net = network(A);
  const named = fakeBrowser(net);
  const workerA = await update(A);

  deploy(net, B);
  net.failing.add("/assets/index-b.js");

  const workerB = await startWorker(B);

  await assert.rejects(workerB.fire("install"));
  assert.equal(workerB.skipped, 0);
  assert.ok(named.has("markhor-offline-a1"));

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
  assert.deepEqual([...named.keys()], ["markhor-offline-b2"]);

  net.online = false;
  assert.deepEqual(await offlineReload(workerB, B), expected(B));

  net.online = true;
  deploy(net, C);

  const workerC = await update(C);

  net.online = false;
  assert.deepEqual(await offlineReload(workerC, C), expected(C));
  assert.deepEqual([...named.keys()], ["markhor-offline-c3"]);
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
