export const ORIGIN = "https://mac.example.test";

type Stored = Map<string, Response>;

export type FakeNetwork = {
  files: Map<string, string>;
  online: boolean;
  failing: Set<string>;
  fetched: string[];
  /* old server: missing paths get the shell */
  spaFallback: boolean;
  onFetch?: (path: string) => void;
};

export function keyOf(request: RequestInfo | URL): string {
  const url = request instanceof Request ? request.url : request;

  return new URL(url, ORIGIN).pathname;
}

export function htmlResponse(body: string): Response {
  return new Response(body, { headers: { "content-type": "text/html" } });
}

function fileResponse(path: string, body: string): Response {
  return path === "/"
    ? htmlResponse(body)
    : new Response(body, { headers: { "content-type": "text/javascript" } });
}

function fakeFetch(network: FakeNetwork) {
  return async (request: RequestInfo | URL): Promise<Response> => {
    const path = keyOf(request);

    if (!network.online) {
      throw new TypeError("offline");
    }

    network.fetched.push(path);
    network.onFetch?.(path);
    const body = network.files.get(path);

    if (network.failing.has(path)) {
      return new Response("missing", { status: 404 });
    }

    if (body === undefined) {
      return network.spaFallback
        ? htmlResponse(network.files.get("/") ?? "")
        : new Response("missing", { status: 404 });
    }

    return fileResponse(path, body);
  };
}

function fakeCache(stored: Stored) {
  return {
    match: async (request: RequestInfo) => stored.get(keyOf(request))?.clone(),
    put: async (request: RequestInfo, response: Response) => {
      stored.set(keyOf(request), response);
    },
  };
}

/* installs fake caches and fetch on globalThis */
export function fakeBrowser(network: FakeNetwork): Map<string, Stored> {
  const named = new Map<string, Stored>();
  const open = async (name: string) => {
    const stored = named.get(name) ?? new Map<string, Response>();

    named.set(name, stored);
    return fakeCache(stored);
  };
  const match = async (request: RequestInfo) =>
    [...named.values()]
      .find((stored) => stored.has(keyOf(request)))
      ?.get(keyOf(request))
      ?.clone();

  Reflect.set(globalThis, "caches", {
    open,
    match,
    has: async (name: string) => named.has(name),
    keys: async () => [...named.keys()],
    delete: async (name: string) => named.delete(name),
  });
  Reflect.set(globalThis, "fetch", fakeFetch(network));

  return named;
}

export function shellOf(build: string): string {
  return `<meta name="markhor-build" content="${build}" />`;
}

/* hashed asset bytes depend only on the path */
export function buildFiles(build: string, assets: string[]): Map<string, string> {
  return new Map([
    ["/", shellOf(build)],
    ...assets.map((path): [string, string] => [path, `asset:${path}`]),
  ]);
}
