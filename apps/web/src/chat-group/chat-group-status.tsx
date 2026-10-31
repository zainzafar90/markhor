import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { useMainView } from "../shell/use-main-view.ts";
import { failedMembers, startedText } from "./chat-group-progress.ts";
import type { ChatGroupSendControls } from "./use-chat-group-send.ts";
import "../styles/chat-group-status.css";

export function ChatGroupStatus(props: { send: ChatGroupSendControls }): ReactElement | null {
  const { state } = props.send;
  const session = useAppSession();
  const [, show] = useMainView();

  switch (state.kind) {
    case "idle": {
      return null;
    }
    case "sending": {
      return (
        <p role="status" className="chat-group-status">
          Starting the agents…
        </p>
      );
    }
    case "failed": {
      return (
        <div role="alert" className="chat-group-status chat-group-status-bad">
          <p>{state.message}</p>
          <div className="chat-group-status-actions">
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
        <div role="status" className="chat-group-status">
          <p>{startedText(group)}</p>
          {failed.length > 0 && (
            <ul className="chat-group-failures">
              {failed.map((member) => (
                <li key={member.command_id}>
                  {member.label}: {member.failure ?? "did not start"}
                </li>
              ))}
            </ul>
          )}
          <div className="chat-group-status-actions">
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
