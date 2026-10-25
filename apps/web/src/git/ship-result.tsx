import type { ReactElement } from "react";

import type { ActionState } from "./use-git-action.ts";
import type { ConfirmWay } from "./ship-request.ts";
import { canBranchOff } from "./ship-request.ts";

/* progress, a done line, a question or a failure; one at a time */
export function ShipResult(props: {
  state: ActionState;
  progress: string | null;
  onAnswer(way: ConfirmWay): void;
  onDismiss(): void;
}): ReactElement | null {
  const { state } = props;

  if (state.kind === "running") {
    return (
      <p className="ship-note" role="status" aria-busy="true">
        {props.progress ?? state.label}
      </p>
    );
  }

  if (props.progress !== null) {
    return (
      <p className="ship-note" role="status" aria-busy="true">
        {props.progress}
      </p>
    );
  }

  if (state.kind === "done") {
    return (
      <p className="ship-note" role="status">
        {state.message}
        {state.repoUrl && (
          <>
            {" "}
            Made a private repo:{" "}
            <a href={state.repoUrl} target="_blank" rel="noreferrer">
              {state.repoUrl.replace("https://", "")}
            </a>
          </>
        )}
      </p>
    );
  }

  if (state.kind === "confirm") {
    return (
      <div className="ship-confirm" role="alertdialog" aria-label="Confirm">
        <p>{state.question}</p>
        <div className="commit-actions">
          <button type="button" className="button" onClick={props.onDismiss}>
            Cancel
          </button>
          {canBranchOff(state.request) && (
            <button type="button" className="button" onClick={() => props.onAnswer("branch_off")}>
              Make a branch and do it there
            </button>
          )}
          <button
            type="button"
            className="button primary"
            onClick={() => props.onAnswer("confirmed")}
          >
            Continue
          </button>
        </div>
      </div>
    );
  }

  if (state.kind === "failed") {
    return (
      <div className="publish-error" role="alert">
        <p>{state.message}</p>
        {state.detail && <pre className="ship-detail">{state.detail}</pre>}
      </div>
    );
  }

  return null;
}
