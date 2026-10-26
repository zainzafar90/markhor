import { useId, type ReactElement } from "react";

import { IS_MAC } from "../palette/use-palette-hotkey.ts";
import { sendNowHint, type SendNow } from "./queued-send-now.ts";

/* quiet, under the queued bubble */
export function SendNowButton(props: {
  state: SendNow;
  busy: boolean;
  onSend(): void;
}): ReactElement {
  const reasonId = useId();
  const reason = props.state.kind === "off" ? props.state.reason : null;

  return (
    <div className="queued-send-now">
      <button
        type="button"
        className="button small quiet"
        data-testid="queued-steer"
        disabled={props.busy || reason !== null}
        aria-describedby={reason ? reasonId : undefined}
        aria-keyshortcuts={IS_MAC ? "Meta+Enter" : "Control+Enter"}
        title={reason ?? "Send this into the running turn"}
        onClick={props.onSend}
      >
        {props.busy ? "Sending…" : "Send now"}
        <kbd className="kbd" aria-hidden="true">
          {sendNowHint(IS_MAC)}
        </kbd>
      </button>
      {reason && (
        <span id={reasonId} className="visually-hidden">
          {reason}
        </span>
      )}
    </div>
  );
}
