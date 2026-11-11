import { useCallback, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { describeServerFailure } from "../../api/markhor-api.ts";

export type StopState =
  | { kind: "idle" }
  | { kind: "asking" }
  /* sent; the sub-agent ends on its own report */
  | { kind: "sent" }
  | { kind: "failed"; message: string };

export function useSubagentStop(runId: string, taskId: string): { state: StopState; stop(): void } {
  const { api } = useAppSession();
  const [state, setState] = useState<StopState>({ kind: "idle" });

  const stop = useCallback(() => {
    setState({ kind: "asking" });

    void api.stopSubagent(runId, taskId).then((result) => {
      setState(
        result.kind === "ok"
          ? { kind: "sent" }
          : { kind: "failed", message: describeServerFailure(result) },
      );
    });
  }, [api, runId, taskId]);

  return { state, stop };
}
