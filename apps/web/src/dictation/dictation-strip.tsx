import type { ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import type { Notice } from "./dictation-notice.ts";
import { formatElapsed } from "./dictation-take.ts";
import type { TakeState, TakeView } from "./dictation-take-types.ts";

const PHASE_TEXT: Record<Exclude<TakeView["phase"], "idle">, string> = {
  starting: "Opening the microphone…",
  listening: "Listening",
  finishing: "Finishing…",
};

function Listening(props: {
  view: Extract<TakeView, { phase: "listening" }>;
  levels: boolean;
  escapeHint: string;
}) {
  const { shown, left } = props.view;

  return (
    <>
      {props.levels && (
        <meter
          className="dictation-meter"
          min={0}
          max={8}
          value={shown.level}
          aria-label="Microphone level"
        />
      )}
      <span className="dictation-time">{formatElapsed(shown.seconds)}</span>
      {left !== null && <span className="dictation-left">Stops in {left} s</span>}
      <span
        className="dictation-partial"
        data-testid="dictation-partial"
        role="status"
        aria-atomic="true"
      >
        {shown.partial}
      </span>
      <span className="dictation-hint">{props.escapeHint}</span>
    </>
  );
}

function NoticeLine(props: {
  notice: Notice;
  onOpenSettings(): void;
  onDismiss(): void;
}): ReactElement {
  const { notice } = props;

  return (
    <p className="dictation-notice" data-kind={notice.kind}>
      {notice.text}
      {notice.action === "open-settings" && (
        <button type="button" className="button" onClick={props.onOpenSettings}>
          Open System Settings
        </button>
      )}
      <button
        type="button"
        className="dictation-dismiss"
        aria-label="Dismiss"
        onClick={props.onDismiss}
      >
        <CloseIcon size={12} />
      </button>
    </p>
  );
}

/* open mic always shows an indicator */
export function DictationStrip(props: {
  state: TakeState;
  levels: boolean;
  escapeHint?: string;
  onOpenSettings(): void;
  onDismiss(): void;
}): ReactElement {
  const { view, notice } = props.state;

  return (
    <>
      {view.phase !== "idle" && (
        <div className="dictation-strip" data-testid="dictation-strip" data-phase={view.phase}>
          <span className="dictation-dot" aria-hidden="true" />
          <span className="dictation-state">{PHASE_TEXT[view.phase]}</span>
          {view.phase === "listening" && (
            <Listening
              view={view}
              levels={props.levels}
              escapeHint={props.escapeHint ?? "Esc cancels"}
            />
          )}
        </div>
      )}
      <div role="status" className="visually-hidden">
        {props.state.inserted !== null && `Added: ${props.state.inserted}`}
      </div>
      <div role="status" className="dictation-status">
        {notice && (
          <NoticeLine
            notice={notice}
            onOpenSettings={props.onOpenSettings}
            onDismiss={props.onDismiss}
          />
        )}
      </div>
    </>
  );
}
