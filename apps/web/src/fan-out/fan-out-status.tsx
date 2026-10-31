import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useMainView } from "../shell/use-main-view.ts";
import { failedMembers, startedText } from "./fan-out-progress.ts";
import type { FanOutSendControls } from "./use-fan-out-send.ts";
import "../styles/fan-out-status.css";

export function FanOutStatus(props: { send: FanOutSendControls }): ReactElement | null {
  const { state } = props.send;
  const session = useAppSession();
  const [, show] = useMainView();

  switch (state.kind) {
    case "idle": {
      return null;
    }
    case "sending": {
      return (
        <p role="status" className="fan-out-status">
          Starting the agents…
        </p>
      );
    }
    case "failed": {
      return (
        <div role="alert" className="fan-out-status fan-out-status-bad">
          <p>{state.message}</p>
          <div className="fan-out-status-actions">
            {state.retryable && (
              <button type="button" className="button small" onClick={props.send.retry}>
                Retry
              </button>
            )}
            <button type="button" className="button small quiet" onClick={props.send.dismiss}>
              Dismiss
            </button>
          </div>
        </div>
      );
    }
    case "partial":
    case "done": {
      const { group } = state.reply;
      const failed = failedMembers(group);

      return (
        <div role="status" className="fan-out-status">
          <p>{startedText(group)}</p>
          {failed.length > 0 && (
            <ul className="fan-out-failures">
              {failed.map((member) => (
                <li key={member.command_id}>
                  {member.label}: {member.failure ?? "did not start"}
                </li>
              ))}
            </ul>
          )}
          <div className="fan-out-status-actions">
            {failed.length > 0 && (
              <button type="button" className="button small" onClick={props.send.retry}>
                Retry
              </button>
            )}
            <button
              type="button"
              className="button small"
              onClick={() =>
                show({ kind: "compare", envKey: session.environment.key, groupId: group.group_id })
              }
            >
              Open compare
            </button>
            <button type="button" className="button small quiet" onClick={props.send.dismiss}>
              Dismiss
            </button>
          </div>
        </div>
      );
    }
  }
}
