import type { ReactElement } from "react";

import { useSubagentStop } from "./use-subagent-stop.ts";

export function SubagentStopButton(props: { runId: string; taskId: string }): ReactElement {
  const { state, stop } = useSubagentStop(props.runId, props.taskId);
  const busy = state.kind === "asking" || state.kind === "sent";

  if (state.kind === "ended") {
    return <p className="modal-text">This sub-agent can no longer be stopped from here.</p>;
  }

  return (
    <>
      {state.kind === "failed" && (
        <p className="message-error" role="alert">
          {state.message}
        </p>
      )}
      <button type="button" className="button" disabled={busy} onClick={stop}>
        {busy ? "Stopping" : "Stop sub-agent"}
      </button>
    </>
  );
}
