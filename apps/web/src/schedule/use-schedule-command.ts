import { useCallback, useState } from "react";

import type { ApiResult } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { scheduleOutcome, type ScheduleOutcome } from "./schedule-outcome.ts";

export type CommandState =
  | { kind: "idle" }
  | { kind: "pending" }
  | { kind: "failed"; message: string };

export type ScheduleCommand = {
  state: CommandState;
  run<T>(call: () => Promise<ApiResult<T>>): Promise<ScheduleOutcome<T>>;
  reset(): void;
};

export function useScheduleCommand(session: AppSession): ScheduleCommand {
  const [state, setState] = useState<CommandState>({ kind: "idle" });
  const { reportUnauthorized } = session;

  const run = useCallback(
    async <T>(call: () => Promise<ApiResult<T>>): Promise<ScheduleOutcome<T>> => {
      setState({ kind: "pending" });

      const outcome = scheduleOutcome(await call(), reportUnauthorized);

      setState(
        outcome.kind === "ok" ? { kind: "idle" } : { kind: "failed", message: outcome.message },
      );
      return outcome;
    },
    [reportUnauthorized],
  );

  const reset = useCallback(() => setState({ kind: "idle" }), []);

  return { state, run, reset };
}
