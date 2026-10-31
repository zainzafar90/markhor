import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useEffect, useState, type ReactElement } from "react";

import { currentOriginSpec, type EnvironmentSpec } from "../environments/environment-spec.ts";
import type { MockApi } from "../mock/mock-api.ts";
import { RichChunkNotice } from "../markdown/rich/rich-chunk-notice.tsx";
import { memoryStorage } from "../send/send-record.ts";
import { readAppMode } from "./app-mode.ts";
import { SessionHost } from "./session-host.tsx";

type ApiState =
  | { kind: "loading" }
  | {
      kind: "ready";
      current: EnvironmentSpec;
      extras: EnvironmentSpec[];
      mock: MockApi | null;
      mockExtras: MockApi[];
    }
  | { kind: "failed"; message: string };

function initialApi(): ApiState {
  if (readAppMode(window.location.search).kind === "mock") {
    return { kind: "loading" };
  }

  return { kind: "ready", current: currentOriginSpec(), extras: [], mock: null, mockExtras: [] };
}

function mockSpec(api: MockApi, id: string, current: boolean, label: string): EnvironmentSpec {
  return {
    ref: {
      key: `mock-${id}`,
      label,
      current,
      machine: current ? { kind: "local" } : { kind: "peer", peer_id: id },
    },
    api,
    storage: memoryStorage(),
    snapshots: undefined,
  };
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

    let active = true;

    import("../mock/mock-demo.ts")
      .then(({ createDemoEnvironments }) => {
        if (!active) {
          return;
        }

        const { vps, mac } = createDemoEnvironments(mode);

        setApi({
          kind: "ready",
          current: mockSpec(vps, "vps", true, "Mac"),
          extras: mac ? [mockSpec(mac, "mac", false, "VPS")] : [],
          mock: vps,
          mockExtras: mac ? [mac] : [],
        });
      })
      .catch((error: unknown) => {
        console.error("markhor: mock failed to load", error);
        setApi({ kind: "failed", message: "The mock server failed to load." });
      });

    return () => {
      active = false;
    };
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
      <SessionHost
        current={api.current}
        extras={api.extras}
        mock={api.mock}
        mockExtras={api.mockExtras}
        perf={mode.kind === "mock" && mode.perf}
        forceOnboarding={mode.kind === "mock" && mode.onboarding}
      />
      <RichChunkNotice />
    </QueryClientProvider>
  );
}
