import { useId, type ReactElement } from "react";

import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { SteerGate } from "../steer/steer-gate.ts";
import type { ComposerSubmit } from "./use-composer-submit.ts";
import "../styles/steer.css";

function SteerButton(props: {
  gate: SteerGate;
  primary: boolean;
  busy: boolean;
  onSteer(): void;
}): ReactElement {
  const reasonId = useId();
  const reason = props.gate.kind === "off" ? props.gate.reason : null;
  const flip = useShortcutHint("composer.flip");

  return (
    <>
      <button
        type={props.primary ? "submit" : "button"}
        className={props.primary ? "button primary composer-steer" : "button composer-steer"}
        data-testid="steer-button"
        disabled={props.gate.kind !== "ready" || props.busy}
        aria-busy={props.busy || undefined}
        aria-describedby={reason ? reasonId : undefined}
        aria-keyshortcuts={props.primary ? "Enter" : flip?.aria}
        title={reason ?? "Send this into the running turn"}
        onClick={props.primary ? undefined : props.onSteer}
      >
        {props.busy ? "Steering…" : "Steer"}
        {props.primary && (
          <kbd className="kbd" aria-hidden="true">
            ↵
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

/* Stop, then the other action, then the default */
export function ComposerActions(props: { submit: ComposerSubmit; running: boolean }): ReactElement {
  const { submit } = props;
  const { gate, state } = submit.steer;
  const reasonId = useId();
  const flip = useShortcutHint("composer.flip");
  const steerFirst = submit.mode === "steer" && gate.kind !== "hidden";
  const hiddenReason = gate.kind === "hidden" ? gate.reason : null;
  const steer = gate.kind !== "hidden" && (
    <SteerButton
      gate={gate}
      primary={steerFirst}
      busy={state.kind === "sending"}
      onSteer={submit.steerNow}
    />
  );

  return (
    <>
      {props.running && (
        <button type="button" className="button" onClick={submit.stop}>
          Stop
        </button>
      )}
      {steerFirst ? (
        <button
          type="button"
          className="button"
          disabled={!submit.canSend}
          aria-keyshortcuts={flip?.aria}
          onClick={() => submit.submit(true)}
        >
          Queue
        </button>
      ) : (
        steer
      )}
      {steerFirst ? (
        steer
      ) : (
        <button
          type="submit"
          className="button primary"
          data-testid="send-button"
          disabled={!submit.canSend}
          title={submit.waiting ?? hiddenReason ?? undefined}
          aria-describedby={hiddenReason ? reasonId : undefined}
        >
          {gate.kind === "hidden" ? "Send" : "Queue"}
          <kbd className="kbd" aria-hidden="true">
            ↵
          </kbd>
        </button>
      )}
      {hiddenReason && (
        <span id={reasonId} className="visually-hidden" data-testid="steer-unavailable">
          {hiddenReason}
        </span>
      )}
    </>
  );
}
