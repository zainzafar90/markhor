import assert from "node:assert/strict";
import { test } from "node:test";

const ORIGIN = "https://mac.example.test";
const OLDEST = "markhor-offline-a0";
const PREVIOUS = "markhor-offline-a1";
const CURRENT = "markhor-offline-b2";
const NEXT = "markhor-offline-c3";

type Stored = Map<string, Response>;

function keyOf(request: RequestInfo): string {
  return new URL(typeof request === "string" ? request : request.url, ORIGIN).pathname;
}

function fakeCaches(seed: Record<string, string[]>): Map<string, Stored> {
  const named = new Map<string, Stored>(
    Object.entries(seed).map(([name, paths]) => [
      name,
      new Map(paths.map((path) => [path, new Response(`${name}${path}`)])),
    ]),
  );
  const open = async (name: string) => {
    const stored = named.get(name) ?? new Map<string, Response>();

    named.set(name, stored);

    return {
      match: async (request: RequestInfo) => stored.get(keyOf(request))?.clone(),
      put: async (request: RequestInfo, response: Response) => {
        stored.set(keyOf(request), response);
      },
    };
  };
  const match = async (request: RequestInfo) =>
    [...named.values()]
      .find((stored) => stored.has(keyOf(request)))
      ?.get(keyOf(request))
      ?.clone();

  Reflect.set(globalThis, "caches", {
    open,
    match,
    keys: async () => [...named.keys()],
    delete: async (name: string) => named.delete(name),
  });

  return named;
}

type Worker = { fire(type: string, extra?: object): Promise<Response | undefined> };
type WorkerModule = typeof import("./offline-cache-worker.ts");

/* a query string loads a fresh build */
async function startWorker(build = "b2"): Promise<Worker> {
  Reflect.set(globalThis, "MARKHOR_BUILD", build);

  const specifier = `./offline-cache-worker.ts?build=${build}`;
  const { listenOffline }: WorkerModule = await import(specifier);
  const listeners = new Map<string, (event: Event) => void>();

  listenOffline({
    location: { origin: ORIGIN },
    skipWaiting: async () => {},
    addEventListener: (type, listener) => listeners.set(type, listener),
  });

  return {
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

      const served = await response;

      await Promise.all(work);
      return served;
    },
  };
}

function assetRequest(path: string): { request: Request } {
  return { request: new Request(`${ORIGIN}${path}`) };
}

function pageRequest(path: string): { request: object } {
  const headers = new Headers({ accept: "text/html" });

  return { request: { method: "GET", url: `${ORIGIN}${path}`, mode: "navigate", headers } };
}

async function offlineReload(worker: Worker): Promise<string[]> {
  const shell = await worker.fire("fetch", pageRequest("/chats/1"));
  const asset = await worker.fire("fetch", assetRequest("/assets/a.js"));

  return [(await shell?.text()) ?? "", (await asset?.text()) ?? ""];
}

test("a new build keeps the previous build's cache", async () => {
  const named = fakeCaches({ [PREVIOUS]: ["/", "/assets/a.js"], [CURRENT]: [] });
  const worker = await startWorker();

  await worker.fire("activate");

  assert.deepEqual([...named.keys()], [PREVIOUS, CURRENT]);
});

test("builds older than the previous one are dropped", async () => {
  const named = fakeCaches({ [OLDEST]: ["/"], [PREVIOUS]: ["/"], [CURRENT]: [] });
  const worker = await startWorker();

  await worker.fire("activate");

  assert.deepEqual([...named.keys()], [PREVIOUS, CURRENT]);
});

test("an asset served from an older build is copied into this one", async () => {
  const named = fakeCaches({ [PREVIOUS]: ["/assets/a.js"], [CURRENT]: [] });
  const worker = await startWorker();

  await worker.fire("fetch", assetRequest("/assets/a.js"));

  assert.ok(named.get(CURRENT)?.has("/assets/a.js"));
});

test("an older shell survives two updates while offline", async (t) => {
  const named = fakeCaches({ [PREVIOUS]: ["/", "/assets/a.js"] });
  const offline = [`${PREVIOUS}/`, `${PREVIOUS}/assets/a.js`];

  t.mock.method(globalThis, "fetch", async () => {
    throw new TypeError("offline");
  });

  const second = await startWorker("b2");

  await second.fire("activate");
  assert.deepEqual(await offlineReload(second), offline);

  const third = await startWorker("c3");

  await third.fire("activate");
  assert.deepEqual(await offlineReload(third), offline);
  assert.deepEqual([...named.keys()], [PREVIOUS, NEXT]);
});
