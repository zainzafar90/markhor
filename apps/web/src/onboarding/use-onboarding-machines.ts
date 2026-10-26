import { useMemo } from "react";

import { useEnvironments, useEnvironmentStatuses } from "../environments/environments-context.tsx";
import type { MachineInfo } from "./onboarding-machines-model.ts";

/* this page's server first, then every peer or pairing */
export function useMachineInfos(): readonly MachineInfo[] {
  const { sessions } = useEnvironments();
  const statuses = useEnvironmentStatuses();

  return useMemo(
    () =>
      sessions.map((session) => ({
        key: session.environment.key,
        label: session.environment.label,
        current: session.environment.current,
        status: statuses.get(session.environment.key) ?? "connecting",
      })),
    [sessions, statuses],
  );
}
