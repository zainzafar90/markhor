export type AppMode = { kind: "server" } | { kind: "mock"; perf: boolean };

/* mock mode exists only in dev builds */
export function readAppMode(search: string): AppMode {
  const params = new URLSearchParams(search);

  if (import.meta.env.DEV && params.get("mock") === "1") {
    return { kind: "mock", perf: params.get("perf") === "1" };
  }

  return { kind: "server" };
}
