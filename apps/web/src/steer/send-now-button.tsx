import { useId, type ReactElement } from "react";

import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { SendNow } from "./queued-send-now.ts";

/* a quiet button in the queued row */
export function SendNowButton(props: {
  state: SendNow;
  busy: boolean;
  onSend(): void;
}): ReactElement {
  const reasonId = useId();
  const reason = props.state.kind === "off" ? props.state.reason : null;
  const hint = useShortcutHint("composer.flip");

  return (
    <>
      <button
        type="button"
        className="message-row-button"
        data-testid="queued-steer"
        disabled={props.busy || reason !== null}
        aria-describedby={reason ? reasonId : undefined}
        aria-keyshortcuts={hint?.aria}
        title={reason ?? "Send this into the running turn"}
        onClick={props.onSend}
      >
        {props.busy ? "Sending…" : "Send now"}
        {hint && (
          <kbd className="kbd" aria-hidden="true">
            {hint.cap}
          </kbd>
        )}
      </button>
      {reason && (
        <span id={reasonId} className="visually-hidden">
          {reason}
        </span>
      )}
    </>
  );
}
