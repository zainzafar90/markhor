import { buildFiles, ORIGIN, shellOf, type FakeNetwork } from "./offline-cache-fake.ts";

export type Build = { name: string; assets: string[] };
export type Worker = {
  skipped: number;
  fire(type: string, extra?: object): Promise<Response | undefined>;
};
type WorkerModule = typeof import("./offline-cache-worker.ts");

/* names lead with the ordered build key */
export const A: Build = {
  name: "1-a",
  assets: ["/favicon.svg", "/assets/index-a.js", "/assets/lazy-1.js"],
};
export const B: Build = {
  name: "2-b",
  assets: ["/favicon.svg", "/assets/index-b.js", "/assets/lazy-1.js"],
};
export const C: Build = {
  name: "3-c",
  assets: ["/favicon.svg", "/assets/index-c.js", "/assets/lazy-1.js"],
};

export function cacheOf(build: Build): string {
  return `markhor-offline-${build.name}`;
}

export function network(build: Build): FakeNetwork {
  return {
    files: buildFiles(build.name, build.assets),
    online: true,
    failing: new Set(),
    fetched: [],
    spaFallback: false,
  };
}

export function deploy(net: FakeNetwork, build: Build): void {
  net.files = buildFiles(build.name, build.assets);
}

/* a query string loads a fresh build */
export async function startWorker(build: Build): Promise<Worker> {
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
export async function update(build: Build): Promise<Worker> {
  const worker = await startWorker(build);

  await worker.fire("install");
  await worker.fire("activate");
  return worker;
}

function pageRequest(path: string): { request: object } {
  const headers = new Headers({ accept: "text/html" });

  return { request: { method: "GET", url: `${ORIGIN}${path}`, mode: "navigate", headers } };
}

export async function load(worker: Worker, path: string): Promise<string> {
  const request = !path.startsWith("/chats/")
    ? { request: new Request(`${ORIGIN}${path}`) }
    : pageRequest(path);
  const response = await worker.fire("fetch", request);

  return (await response?.text()) ?? "no response";
}

export async function offlineReload(worker: Worker, build: Build): Promise<string[]> {
  return Promise.all(["/chats/1", ...build.assets].map((path) => load(worker, path)));
}

export function expected(build: Build): string[] {
  return [shellOf(build.name), ...build.assets.map((path) => `asset:${path}`)];
}
