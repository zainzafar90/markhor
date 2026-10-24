import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useEffect, useState, type ReactElement } from "react";

import { createHttpApi } from "../api/http-api.ts";
import type { ZenroApi } from "../api/zenro-api.ts";
import { readStoredToken } from "../auth/auth-token.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { readAppMode } from "./app-mode.ts";
import { SessionHost } from "./session-host.tsx";

type ApiState =
  | { kind: "loading" }
  | { kind: "ready"; api: ZenroApi; mock: MockApi | null }
  | { kind: "failed"; message: string };

function initialApi(): ApiState {
  if (readAppMode(window.location.search).kind === "mock") {
    return { kind: "loading" };
  }

  return { kind: "ready", api: createHttpApi({ baseUrl: "", token: readStoredToken }), mock: null };
}

export function AppRoot(): ReactElement {
  const [mode] = useState(() => readAppMode(window.location.search));
  const [api, setApi] = useState<ApiState>(initialApi);
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: { queries: { retry: false, refetchOnWindowFocus: false } },
      }),
  );

  useEffect(() => {
    if (!import.meta.env.DEV || mode.kind !== "mock") {
      return;
    }

    import("../mock/mock-demo.ts")
      .then(({ createDemoMockApi }) => {
        const mock = createDemoMockApi({ perf: mode.perf, empty: mode.empty });
        setApi({ kind: "ready", api: mock, mock });
      })
      .catch((error: unknown) => {
        console.error("zenro: mock failed to load", error);
        setApi({ kind: "failed", message: "The mock server failed to load." });
      });
  }, [mode]);

  if (api.kind === "loading") {
    return <p className="boot-status">Starting mock server…</p>;
  }

  if (api.kind === "failed") {
    return (
      <p className="boot-status" role="alert">
        {api.message}
      </p>
    );
  }

  return (
    <QueryClientProvider client={queryClient}>
      <SessionHost api={api.api} mock={api.mock} perf={mode.kind === "mock" && mode.perf} />
    </QueryClientProvider>
  );
}
