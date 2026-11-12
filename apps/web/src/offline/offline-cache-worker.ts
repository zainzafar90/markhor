import { fetchRule, SHELL_KEY } from "./offline-fetch-rule.ts";
import { precache } from "./offline-precache.ts";

const CACHE_PREFIX = "markhor-offline-";
const CACHE = `${CACHE_PREFIX}${MARKHOR_BUILD}`;
const PRECACHE: readonly string[] = MARKHOR_PRECACHE;

type Waitable = Event & { waitUntil(promise: Promise<unknown>): void };
type FetchLike = Waitable & { request: Request; respondWith(response: Promise<Response>): void };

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

/* server varies on Origin; files do not */
async function cachedCopy(key: RequestInfo): Promise<Response | undefined> {
  const cache = await caches.open(CACHE);

  return cache.match(key, { ignoreVary: true });
}

async function cacheFirst(request: Request): Promise<Response> {
  return (await cachedCopy(request)) ?? fetch(request);
}

async function shellNetworkFirst(request: Request): Promise<Response> {
  let response: Response;

  try {
    response = await fetch(request);
  } catch (error) {
    const cached = await cachedCopy(SHELL_KEY);

    if (cached) {
      return cached;
    }

    throw error;
  }

  return response.ok ? response : ((await cachedCopy(SHELL_KEY)) ?? response);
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
    event.respondWith(cacheFirst(request));
  } else if (rule === "shell") {
    event.respondWith(shellNetworkFirst(request));
  }
}

/* unordered old-style names sort first */
function buildOrder(name: string): number {
  const order = /^markhor-offline-(\d+)-/.exec(name)?.[1];

  return order === undefined ? -1 : Number(order);
}

/* a newer build may be installing beside us */
function olderCaches(names: readonly string[], own: string): string[] {
  return names.filter(
    (name) => name.startsWith(CACHE_PREFIX) && buildOrder(name) < buildOrder(own),
  );
}

async function dropOlderCaches(): Promise<void> {
  const older = olderCaches(await caches.keys(), CACHE);

  await Promise.all(older.map((name) => caches.delete(name)));
}

async function install(scope: OfflineScope): Promise<void> {
  const job = {
    cache: CACHE,
    build: MARKHOR_BUILD,
    paths: PRECACHE,
    origin: scope.location.origin,
  };

  try {
    await precache(job);
  } catch (error) {
    console.error(`markhor: offline precache of ${CACHE} failed`, error);
    await caches.delete(CACHE);
    throw error;
  }

  await scope.skipWaiting();
}

export function listenOffline(scope: OfflineScope): void {
  scope.addEventListener("install", (event) => {
    if (isWaitable(event)) {
      event.waitUntil(install(scope));
    }
  });

  /* this build's cache is complete by now */
  scope.addEventListener("activate", (event) => {
    if (isWaitable(event)) {
      event.waitUntil(dropOlderCaches());
    }
  });

  scope.addEventListener("fetch", (event) => {
    if (isFetch(event)) {
      respond(event, scope.location.origin);
    }
  });
}
