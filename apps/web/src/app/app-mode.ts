export type AppMode =
  | { kind: "server" }
  | { kind: "mock"; perf: boolean; empty: boolean; projects: number; onboarding: boolean };

/* mock mode exists only in dev builds */
export function readAppMode(search: string): AppMode {
  const params = new URLSearchParams(search);

  if (import.meta.env.DEV && params.get("mock") === "1") {
    return {
      kind: "mock",
      perf: params.get("perf") === "1",
      empty: params.get("seed") === "0",
      projects: Number(params.get("projects") ?? "0") || 0,
      /* start first-run setup even though the mock has chats */
      onboarding: params.get("onboarding") === "1",
    };
  }

  return { kind: "server" };
}
