import type { EnvironmentRef } from "../app/app-session.ts";
import type { ProbeState, ProbeTarget } from "./server-probe.ts";

export type ServerDot = "online" | "checking" | "offline" | "unauthorized" | "off";

export function describeServer(
  probe: ProbeState | undefined,
  off: boolean,
): { dot: ServerDot; label: string } {
  if (off) {
    return { dot: "off", label: "Switched off" };
  }

  switch (probe?.kind) {
    case "online": {
      return { dot: "online", label: "Online" };
    }
    case "offline": {
      return { dot: "offline", label: `Offline · ${probe.reason}` };
    }
    case "unauthorized": {
      return { dot: "unauthorized", label: "Needs pairing again" };
    }
    case "checking":
    case undefined: {
      return { dot: "checking", label: "Checking…" };
    }
  }
}

/* a switched-off server has no session, so it is not here */
export function probeTargets(
  sessions: readonly { environment: EnvironmentRef; api: ProbeTarget["api"] }[],
): ProbeTarget[] {
  return sessions.map((session) => ({ key: session.environment.key, api: session.api }));
}
