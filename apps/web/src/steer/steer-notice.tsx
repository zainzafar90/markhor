import type { ReactElement } from "react";

import type { SteerState } from "./use-composer-steer.ts";

/* the text stays in the composer either way */
export function SteerNotice(props: {
  state: SteerState;
  onSendAsNew(): void;
  onDismiss(): void;
}): ReactElement | null {
  const { state } = props;

  if (state.kind === "idle" || state.kind === "sending") {
    return null;
  }

  return (
    <div className="steer-notice" role="alert" data-testid="steer-notice" data-kind={state.kind}>
      <span>{state.message}</span>
      {state.kind === "mismatch" && (
        <button type="button" className="button small" onClick={props.onSendAsNew}>
          Send as new message
        </button>
      )}
      <button type="button" className="button small quiet" onClick={props.onDismiss}>
        {state.kind === "broken" ? "Discard saved steer" : "Dismiss"}
      </button>
    </div>
  );
}
