import type { ReactElement } from "react";

import { safeWebHref } from "../markdown/parse/markdown-href.ts";
import type { ActionState } from "./use-git-action.ts";
import type { ConfirmWay } from "./ship-request.ts";
import { canBranchOff } from "./ship-request.ts";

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
    const repoHref = safeWebHref(state.repoUrl);

    return (
      <p className="ship-note" role="status">
        {state.message}
        {repoHref !== null && (
          <>
            {" "}
            Made a private repo:{" "}
            <a href={repoHref} target="_blank" rel="noreferrer">
              {repoHref.replace("https://", "")}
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
