import type { ApiResult } from "./zenro-api.ts";

const NOT_LOADED: ApiResult<never> = {
  kind: "unknown",
  reason: "network error: the client code did not load",
};

function callMethod(client: object, name: string, args: unknown[]): unknown {
  const method: unknown = Reflect.get(client, name);

  if (typeof method !== "function") {
    throw new Error(`zenro: the api client has no method ${name}`);
  }

  return Reflect.apply(method, client, args);
}

/* keeps rarely used clients out of the main bundle; methods all return promises */
export function createLazyApi<A extends object>(
  methods: Record<keyof A, true>,
  load: () => Promise<A>,
): A {
  let loading: Promise<A> | null = null;
  const api = {} as A;

  function loaded(): Promise<A> {
    loading ??= load().catch((error: unknown) => {
      loading = null;
      console.error("zenro: an api client failed to load", error);
      throw error;
    });

    return loading;
  }

  function forward(name: string, args: unknown[]): Promise<unknown> {
    return loaded().then(
      (client) => callMethod(client, name, args),
      () => NOT_LOADED,
    );
  }

  for (const name of Object.keys(methods)) {
    Object.defineProperty(api, name, {
      enumerable: true,
      value: (...args: unknown[]) => forward(name, args),
    });
  }

  return api;
}
