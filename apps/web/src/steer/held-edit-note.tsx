import { useSyncExternalStore, type ReactElement } from "react";

import { sendNowHold } from "./send-now-hold.ts";
import "../styles/queued-message.css";

const SENT_ELSEWHERE = "This message went out from another tab before you saved your edit.";

/* an edit the row lost when it left the queue: shown until dismissed */
export function HeldEditNote(props: { commandId: string }): ReactElement | null {
  const held = useSyncExternalStore(sendNowHold.subscribe, () => sendNowHold.read(props.commandId));

  if (held === undefined || held.kind === "sending") {
    return null;
  }

  return (
    <div className="held-edit" role="alert">
      <p className="message-error">
        {held.kind === "refused" ? held.message : SENT_ELSEWHERE} Your edit was not sent:
      </p>
      <pre className="held-edit-text">{held.text}</pre>
      <button
        type="button"
        className="button small quiet"
        onClick={() => sendNowHold.dismiss(props.commandId)}
      >
        Dismiss
      </button>
    </div>
  );
}
