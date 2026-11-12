import { fetchRule, SHELL_KEY } from "./offline-fetch-rule.ts";
import { COMPLETE_KEY, precache } from "./offline-precache.ts";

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

async function isComplete(name: string): Promise<boolean> {
  if (!(await caches.has(name))) {
    return false;
  }

  const cache = await caches.open(name);

  return (await cache.match(COMPLETE_KEY)) !== undefined;
}

async function otherCaches(): Promise<string[]> {
  const names = await caches.keys();

  return names.filter((name) => name.startsWith(CACHE_PREFIX) && name !== CACHE);
}

/* another build's cache may outlive ours */
async function completeCache(): Promise<string | undefined> {
  if (await isComplete(CACHE)) {
    return CACHE;
  }

  for (const name of await otherCaches()) {
    if (await isComplete(name)) {
      return name;
    }
  }

  return undefined;
}

/* server varies on Origin; files do not */
async function cachedCopy(key: RequestInfo): Promise<Response | undefined> {
  const name = await completeCache();

  if (name === undefined) {
    return undefined;
  }

  const cache = await caches.open(name);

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

async function dropOtherCaches(): Promise<void> {
  if (!(await isComplete(CACHE))) {
    console.warn(`markhor: ${CACHE} is incomplete; keeping other caches`);
    return;
  }

  const others = await otherCaches();

  await Promise.all(others.map((name) => caches.delete(name)));
}

async function install(scope: OfflineScope): Promise<void> {
  const job = {
    cache: CACHE,
    build: MARKHOR_BUILD,
    paths: PRECACHE,
    origin: scope.location.origin,
  };

  if (await isComplete(CACHE)) {
    await scope.skipWaiting();
    return;
  }

  /* never delete a cache another worker filled */
  const existed = await caches.has(CACHE);

  try {
    await precache(job);
  } catch (error) {
    console.error(`markhor: offline precache of ${CACHE} failed`, error);

    if (!existed) {
      await caches.delete(CACHE);
    }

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

  scope.addEventListener("activate", (event) => {
    if (isWaitable(event)) {
      event.waitUntil(dropOtherCaches());
    }
  });

  scope.addEventListener("fetch", (event) => {
    if (isFetch(event)) {
      respond(event, scope.location.origin);
    }
  });
}
