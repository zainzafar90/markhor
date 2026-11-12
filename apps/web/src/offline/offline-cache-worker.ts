import { fetchRule, readWarmUrls, SHELL_KEY } from "./offline-fetch-rule.ts";

/* a new build drops older caches */
const CACHE_PREFIX = "markhor-offline-";
const CACHE = `${CACHE_PREFIX}${MARKHOR_BUILD}`;

type Waitable = Event & { waitUntil(promise: Promise<unknown>): void };
type FetchLike = Waitable & { request: Request; respondWith(response: Promise<Response>): void };
type MessageLike = Waitable & { data: unknown };

export type OfflineScope = {
  location: { origin: string };
  skipWaiting(): Promise<void>;
  addEventListener(type: string, listener: (event: Event) => void): void;
};

export function isOfflineScope(scope: unknown): scope is OfflineScope {
  return typeof scope === "object" && scope !== null && "skipWaiting" in scope && "caches" in scope;
}

function isWaitable(event: Event): event is Waitable {
  return "waitUntil" in event;
}

function isFetch(event: Event): event is FetchLike {
  return isWaitable(event) && "request" in event && "respondWith" in event;
}

function isMessage(event: Event): event is MessageLike {
  return isWaitable(event) && "data" in event;
}

function logged(task: Promise<unknown>, what: string): Promise<void> {
  return task.then(
    () => {},
    (error: unknown) => console.error(`markhor: offline cache could not ${what}`, error),
  );
}

async function store(key: RequestInfo, response: Response): Promise<void> {
  const cache = await caches.open(CACHE);

  await cache.put(key, response);
}

/* server varies on Origin; files do not */
function anyCopy(key: RequestInfo): Promise<Response | undefined> {
  return caches.match(key, { ignoreVary: true });
}

async function ownCopy(key: RequestInfo): Promise<Response | undefined> {
  const own = await caches.open(CACHE);

  return own.match(key, { ignoreVary: true });
}

/* this build first; older builds fill gaps */
async function cachedCopy(key: RequestInfo): Promise<Response | undefined> {
  return (await ownCopy(key)) ?? anyCopy(key);
}

function isHtml(response: Response): boolean {
  return (response.headers.get("content-type") ?? "").includes("text/html");
}

/* copy older builds' hits so this stands alone */
async function cacheFirst(event: FetchLike): Promise<Response> {
  const mine = await ownCopy(event.request);

  if (mine) {
    return mine;
  }

  const hit = await anyCopy(event.request);

  if (hit) {
    event.waitUntil(logged(store(event.request, hit.clone()), "keep an older asset"));
    return hit;
  }

  const response = await fetch(event.request);

  if (response.ok) {
    event.waitUntil(logged(store(event.request, response.clone()), "store an asset"));
  }

  return response;
}

/* the fallback key differs for the shell */
async function networkFirst(event: FetchLike, key: RequestInfo): Promise<Response> {
  const shell = key === SHELL_KEY;
  let response: Response;

  try {
    response = await fetch(event.request);
  } catch (error) {
    const cached = await cachedCopy(key);

    if (cached) {
      return cached;
    }

    throw error;
  }

  if (response.ok && (!shell || isHtml(response))) {
    event.waitUntil(logged(store(key, response.clone()), "store a page"));
    return response;
  }

  return response.ok ? response : ((await cachedCopy(key)) ?? response);
}

function respond(event: FetchLike, origin: string): void {
  const { request } = event;
  const rule = fetchRule({
    method: request.method,
    url: request.url,
    mode: request.mode,
    accept: request.headers.get("accept") ?? "",
    authorized: request.headers.has("authorization"),
    origin,
  });

  if (rule === "cache_first") {
    event.respondWith(cacheFirst(event));
  } else if (rule === "network_first") {
    event.respondWith(networkFirst(event, request));
  } else if (rule === "shell") {
    event.respondWith(networkFirst(event, SHELL_KEY));
  }
}

async function hasShell(name: string): Promise<boolean> {
  const cache = await caches.open(name);

  return (await cache.match(SHELL_KEY, { ignoreVary: true })) !== undefined;
}

/* keys() lists caches oldest first */
async function dropOldCaches(): Promise<void> {
  const names = await caches.keys();
  const old = names.filter((name) => name.startsWith(CACHE_PREFIX) && name !== CACHE);
  const shells = await Promise.all(old.map(hasShell));
  const fallback = old.findLast((_name, index) => shells[index]);

  await Promise.all(old.filter((name) => name !== fallback).map((name) => caches.delete(name)));
}

async function warm(urls: string[]): Promise<void> {
  const cache = await caches.open(CACHE);
  const hits = await Promise.all(urls.map((url) => cache.match(url, { ignoreVary: true })));
  const missing = urls.filter((_url, index) => hits[index] === undefined);

  await cache.addAll(missing);
}

export function listenOffline(scope: OfflineScope): void {
  scope.addEventListener("install", (event) => {
    if (isWaitable(event)) {
      event.waitUntil(scope.skipWaiting());
    }
  });

  /* the newest older shell stays usable offline */
  scope.addEventListener("activate", (event) => {
    if (isWaitable(event)) {
      event.waitUntil(logged(dropOldCaches(), "drop old caches"));
    }
  });

  scope.addEventListener("fetch", (event) => {
    if (isFetch(event)) {
      respond(event, scope.location.origin);
    }
  });

  scope.addEventListener("message", (event) => {
    const urls = isMessage(event) ? readWarmUrls(event.data, scope.location.origin) : null;

    if (isMessage(event) && urls !== null) {
      event.waitUntil(logged(warm(urls), "warm the loaded files"));
    }
  });
}
