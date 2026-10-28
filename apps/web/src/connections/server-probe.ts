import type { ZenroApi } from "../api/zenro-api.ts";

/* offline and unauthorized stay apart: only one needs a new pairing */
export type ProbeState =
  | { kind: "checking" }
  | { kind: "online"; environmentId: string; agents: readonly string[] }
  | { kind: "unauthorized" }
  | { kind: "offline"; reason: string };

export type ProbeTarget = { key: string; api: Pick<ZenroApi, "getEnvironment"> };

export async function probeServer(api: ProbeTarget["api"]): Promise<ProbeState> {
  const result = await api.getEnvironment();

  switch (result.kind) {
    case "ok": {
      return {
        kind: "online",
        environmentId: result.value.environment_id,
        agents: result.value.harnesses,
      };
    }
    case "rejected": {
      return result.status === 401
        ? { kind: "unauthorized" }
        : { kind: "offline", reason: result.error.message };
    }
    case "unknown": {
      return { kind: "offline", reason: result.reason };
    }
  }
}

export type ProbingOptions = {
  targets: readonly ProbeTarget[];
  intervalMs: number;
  timers: {
    setInterval(run: () => void, ms: number): number;
    clearInterval(handle: number): void;
  };
  visible(): boolean;
  onState(key: string, state: ProbeState): void;
};

/* one check per server in flight; stop drops late replies */
export function startProbing(options: ProbingOptions): () => void {
  const inFlight = new Set<string>();
  let stopped = false;

  function check(target: ProbeTarget): void {
    if (inFlight.has(target.key)) {
      return;
    }

    inFlight.add(target.key);

    void probeServer(target.api).then((state) => {
      inFlight.delete(target.key);

      if (!stopped) {
        options.onState(target.key, state);
      }
    });
  }

  options.targets.forEach(check);

  const handle = options.timers.setInterval(() => {
    if (options.visible()) {
      options.targets.forEach(check);
    }
  }, options.intervalMs);

  return () => {
    stopped = true;
    options.timers.clearInterval(handle);
  };
}
