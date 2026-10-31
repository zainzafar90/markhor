import type { ReactElement } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import { TERMINAL_WARNING } from "./import-copy.ts";
import type { ImportState } from "./use-session-import.ts";

export type PickedSession = {
  harness: Harness;
  nativeSessionId: string;
  title: string;
  maybeOpen: boolean;
};

export function ImportConfirm(props: {
  picked: PickedSession;
  state: ImportState;
  offline: boolean;
  onImport(): void;
  onBack(): void;
}): ReactElement {
  const { picked, state } = props;

  return (
    <div className="import-confirm">
      <p className="modal-text">
        Import <strong>{picked.title}</strong> from {HARNESS_LABEL[picked.harness]}? Markhor shows
        its last 200 messages and keeps going in the same session.
      </p>
      <p className="modal-text muted mono-id">{picked.nativeSessionId}</p>
      {picked.maybeOpen && (
        <p className="import-warning" role="alert">
          {TERMINAL_WARNING}
        </p>
      )}
      {props.offline && (
        <p className="modal-text muted" role="status">
          Can't reach the server. Import needs it.
        </p>
      )}
      {state.kind === "failed" && (
        <p className="message-error" role="alert">
          {state.message}
        </p>
      )}
      <div className="modal-actions">
        <button type="button" className="button" onClick={props.onBack}>
          Back
        </button>
        <button
          type="button"
          className="button primary"
          autoFocus
          disabled={props.offline || state.kind === "importing"}
          onClick={props.onImport}
        >
          {state.kind === "importing" ? "Importing…" : "Import"}
        </button>
      </div>
    </div>
  );
}
