import { fetchRule, SHELL_KEY } from "./offline-fetch-rule.ts";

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

/* hashed names: same url, same bytes */
async function reuseOlder(cache: Cache, path: string): Promise<boolean> {
  if (!path.startsWith("/assets/")) {
    return false;
  }

  const older = await caches.match(path, { ignoreVary: true });

  if (older === undefined) {
    return false;
  }

  await cache.put(path, older);
  return true;
}

async function download(cache: Cache, origin: string, path: string): Promise<void> {
  const response = await fetch(new Request(new URL(path, origin), { cache: "no-cache" }));

  if (!response.ok) {
    throw new Error(`precache ${path} answered ${response.status}`);
  }

  await cache.put(path, response);
}

async function drain(cache: Cache, origin: string, queue: string[]): Promise<void> {
  for (let path = queue.shift(); path !== undefined; path = queue.shift()) {
    try {
      await download(cache, origin, path);
    } catch (error) {
      queue.length = 0;
      throw error;
    }
  }
}

/* any failed file fails the install */
async function precache(origin: string): Promise<void> {
  const cache = await caches.open(CACHE);
  const reused = await Promise.all(PRECACHE.map((path) => reuseOlder(cache, path)));
  const queue = PRECACHE.filter((_path, index) => !reused[index]);

  /* two lanes leave sockets free for the page */
  await Promise.all([drain(cache, origin, queue), drain(cache, origin, queue)]);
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

async function dropOtherCaches(): Promise<void> {
  const names = await caches.keys();
  const other = names.filter((name) => name.startsWith(CACHE_PREFIX) && name !== CACHE);

  await Promise.all(other.map((name) => caches.delete(name)));
}

async function install(scope: OfflineScope): Promise<void> {
  try {
    await precache(scope.location.origin);
  } catch (error) {
    console.error(`markhor: offline precache of ${CACHE} failed`, error);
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
      event.waitUntil(dropOtherCaches());
    }
  });

  scope.addEventListener("fetch", (event) => {
    if (isFetch(event)) {
      respond(event, scope.location.origin);
    }
  });
}
