type AppMode =
  | { kind: "server" }
  | {
      kind: "mock";
      perf: boolean;
      empty: boolean;
      projects: number;
      onboarding: boolean;
      stepMs: number;
      latencyMs: number;
    };

/* mock mode exists only in dev builds */
export function readAppMode(search: string): AppMode {
  const params = new URLSearchParams(search);

  if (import.meta.env.DEV && params.get("mock") === "1") {
    return {
      kind: "mock",
      perf: params.get("perf") === "1",
      empty: params.get("seed") === "0",
      projects: Number(params.get("projects") ?? "0") || 0,
      /* force setup even though the mock has chats */
      onboarding: params.get("onboarding") === "1",
      /* slows the mock so the waiting line shows */
      stepMs: Number(params.get("delay") ?? "50") || 50,
      latencyMs: Number(params.get("latency") ?? "40") || 40,
    };
  }

  return { kind: "server" };
}
