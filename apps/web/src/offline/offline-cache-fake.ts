export const ORIGIN = "https://mac.example.test";

type Stored = Map<string, Response>;

export type FakeNetwork = {
  files: Map<string, string>;
  online: boolean;
  failing: Set<string>;
  fetched: string[];
};

export function keyOf(request: RequestInfo | URL): string {
  const url = request instanceof Request ? request.url : request;

  return new URL(url, ORIGIN).pathname;
}

function fakeFetch(network: FakeNetwork) {
  return async (request: RequestInfo | URL): Promise<Response> => {
    const path = keyOf(request);

    if (!network.online) {
      throw new TypeError("offline");
    }

    network.fetched.push(path);
    const body = network.files.get(path);

    if (body === undefined || network.failing.has(path)) {
      return new Response("missing", { status: 404 });
    }

    return new Response(body);
  };
}

function fakeCache(stored: Stored, network: FakeNetwork) {
  const fetchOne = fakeFetch(network);

  return {
    match: async (request: RequestInfo) => stored.get(keyOf(request))?.clone(),
    put: async (request: RequestInfo, response: Response) => {
      stored.set(keyOf(request), response);
    },
    /* all or nothing, like Cache.addAll */
    addAll: async (requests: RequestInfo[]) => {
      const responses = await Promise.all(requests.map(fetchOne));

      if (responses.some((response) => !response.ok)) {
        throw new TypeError("addAll: a request failed");
      }

      requests.forEach((request, index) => stored.set(keyOf(request), responses[index]!));
    },
  };
}

/* installs fake caches and fetch on globalThis */
export function fakeBrowser(network: FakeNetwork): Map<string, Stored> {
  const named = new Map<string, Stored>();
  const open = async (name: string) => {
    const stored = named.get(name) ?? new Map<string, Response>();

    named.set(name, stored);
    return fakeCache(stored, network);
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
  Reflect.set(globalThis, "fetch", fakeFetch(network));

  return named;
}

/* hashed asset bytes depend only on the path */
export function buildFiles(build: string, assets: string[]): Map<string, string> {
  return new Map([
    ["/", `${build}:shell`],
    ...assets.map((path): [string, string] => [path, `asset:${path}`]),
  ]);
}
