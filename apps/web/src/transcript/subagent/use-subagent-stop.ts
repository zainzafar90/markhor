import { useCallback, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { stopStateOf, type StopState } from "./subagent-stop-state.ts";

export function useSubagentStop(runId: string, taskId: string): { state: StopState; stop(): void } {
  const { api } = useAppSession();
  const [state, setState] = useState<StopState>({ kind: "idle" });

  const stop = useCallback(() => {
    setState({ kind: "asking" });

    void api.stopSubagent(runId, taskId).then((result) => {
      setState(stopStateOf(result));
    });
  }, [api, runId, taskId]);

  return { state, stop };
}
