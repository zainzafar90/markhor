import type { MarkhorApi } from "../api/markhor-api.ts";

/* unauthorized needs pairing again; offline does not */
export type ProbeState =
  | { kind: "checking" }
  | { kind: "online"; environmentId: string; agents: readonly string[] }
  | { kind: "unauthorized" }
  | { kind: "offline"; reason: string };

export type ProbeTarget = { key: string; api: Pick<MarkhorApi, "getEnvironment"> };

export async function probeServer(
  api: ProbeTarget["api"],
  signal?: AbortSignal,
): Promise<ProbeState> {
  const result = await api.getEnvironment(signal);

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
  onShown?(run: () => void): () => void;
  onState(key: string, state: ProbeState): void;
};

/* stop aborts checks and drops late replies */
export function startProbing(options: ProbingOptions): () => void {
  const inFlight = new Set<string>();
  const aborter = new AbortController();
  let stopped = false;

  function checkAll(): void {
    if (options.visible()) {
      options.targets.forEach(check);
    }
  }

  function check(target: ProbeTarget): void {
    if (inFlight.has(target.key)) {
      return;
    }

    inFlight.add(target.key);

    void probeServer(target.api, aborter.signal).then((state) => {
      inFlight.delete(target.key);

      if (!stopped) {
        options.onState(target.key, state);
      }
    });
  }

  checkAll();

  const handle = options.timers.setInterval(checkAll, options.intervalMs);
  const unlisten = options.onShown?.(checkAll);

  return () => {
    stopped = true;
    aborter.abort();
    unlisten?.();
    options.timers.clearInterval(handle);
  };
}
