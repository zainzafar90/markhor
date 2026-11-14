import { useId, type ReactElement } from "react";

import { haptic } from "../shell/haptic.ts";
import { useDrawerScope } from "../shell/use-shell-width.ts";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { SteerGate } from "../steer/steer-gate.ts";
import type { ComposerSubmit } from "./composer-submit-state.ts";
import "../styles/steer.css";

function SendArrow(): ReactElement {
  return (
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path
        d="M8 13V3M3.5 7.5 8 3l4.5 4.5"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function steerClass(primary: boolean, round: boolean): string {
  if (round) {
    return "button primary composer-send-round";
  }

  return primary ? "button primary composer-steer" : "button composer-steer";
}

function steerLabel(busy: boolean): string {
  return busy ? "Steering…" : "Steer";
}

function SteerButton(props: {
  gate: SteerGate;
  primary: boolean;
  busy: boolean;
  round: boolean;
  onSteer(): void;
}): ReactElement {
  const reasonId = useId();
  const reason = props.gate.kind === "off" ? props.gate.reason : null;
  const flip = useShortcutHint("composer.flip");

  return (
    <>
      <button
        type={props.primary ? "submit" : "button"}
        className={steerClass(props.primary, props.round)}
        data-testid="steer-button"
        aria-label={props.round ? "Steer" : undefined}
        disabled={props.gate.kind !== "ready" || props.busy}
        aria-busy={props.busy || undefined}
        aria-describedby={reason ? reasonId : undefined}
        aria-keyshortcuts={props.primary ? "Enter" : flip?.aria}
        title={reason ?? "Send this into the running turn"}
        onClick={props.primary ? undefined : props.onSteer}
      >
        {props.round ? <SendArrow /> : steerLabel(props.busy)}
        {props.primary && !props.round && (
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

function describedBy(...ids: (string | null)[]): string | undefined {
  const used = ids.filter((id) => id !== null);

  return used.length > 0 ? used.join(" ") : undefined;
}

/* order: Stop, other, default; phones drop other */
export function ComposerActions(props: { submit: ComposerSubmit; running: boolean }): ReactElement {
  const { submit } = props;
  const { gate, state } = submit.steer;
  const reasonId = useId();
  const waitId = useId();
  const flip = useShortcutHint("composer.flip");
  const desktop = useDrawerScope() === null;
  const sendLabel = gate.kind === "hidden" ? "Send" : "Queue";
  const steerFirst = submit.mode === "steer" && gate.kind !== "hidden";
  const hiddenReason = gate.kind === "hidden" ? gate.reason : null;
  const steer = gate.kind !== "hidden" && (
    <SteerButton
      gate={gate}
      primary={steerFirst}
      busy={state.kind === "sending"}
      round={!desktop}
      onSteer={submit.steerNow}
    />
  );
  const queueButton = steerFirst && desktop && (
    <button
      type="button"
      className="button"
      disabled={!submit.canSend}
      aria-keyshortcuts={flip?.aria}
      onClick={() => submit.submit(true)}
    >
      Queue
    </button>
  );
  /* while running, an empty box needs only Stop */
  const nothingToSend = props.running && !submit.canSend;
  const sendButton = (
    <button
      type="submit"
      className="button primary composer-send-round"
      data-testid="send-button"
      onClick={() => haptic("send")}
      disabled={!submit.canSend}
      title={submit.waiting ?? hiddenReason ?? undefined}
      aria-label={sendLabel}
      aria-describedby={describedBy(hiddenReason ? reasonId : null, submit.waiting ? waitId : null)}
    >
      <SendArrow />
    </button>
  );

  const primaryAction = steerFirst ? steer : sendButton;

  return (
    <>
      {props.running && (
        <button
          type="button"
          className="button composer-stop composer-stop-round"
          aria-label={submit.stopPending ? "Stopping" : "Stop"}
          aria-busy={submit.stopPending || undefined}
          disabled={submit.stopPending}
          title={submit.stopPending ? "Stopping…" : "Stop (Esc)"}
          aria-keyshortcuts={desktop ? "Escape" : undefined}
          onClick={() => {
            haptic("stop");
            submit.stop();
          }}
        >
          <span
            className={submit.stopPending ? "stop-pending" : "stop-square"}
            aria-hidden="true"
          />
        </button>
      )}
      {queueButton}
      {!steerFirst && desktop && submit.canSend && steer}
      {!nothingToSend && primaryAction}
      {hiddenReason && (
        <span id={reasonId} className="visually-hidden" data-testid="steer-unavailable">
          {hiddenReason}
        </span>
      )}
      {submit.waiting && (
        <span id={waitId} className="visually-hidden">
          {submit.waiting}
        </span>
      )}
    </>
  );
}
