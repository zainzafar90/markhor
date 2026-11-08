import type { ReactElement } from "react";

import type { ReanchorState } from "../moved/pr-review-reanchor-state.ts";
import type { Anchoring } from "../moved/pr-review-reanchor.ts";

const NOTES: Record<Anchoring, string | null> = {
  in_diff: "still in the diff; the line may have moved",
  outdated: "no longer in the diff",
  unchecked: null,
};

export function hasOutdated(state: ReanchorState): boolean {
  return state.kind === "done" && state.anchoring.includes("outdated");
}

function noteOf(state: ReanchorState, index: number): string | null {
  if (state.kind !== "done") {
    return null;
  }

  const found = state.anchoring[index];

  return found === undefined ? null : NOTES[found];
}

export function PrReviewMoved(props: {
  places: readonly string[];
  anchoring: ReanchorState;
  sending: boolean;
  onSubmit(): void;
  onKeep(): void;
}): ReactElement {
  const outdated = hasOutdated(props.anchoring);
  const checking = props.anchoring.kind === "checking";

  return (
    <div className="pr-review-moved" role="alertdialog" aria-label="New commits since you started">
      <p>
        The pull request has new commits since these comments were written. Their lines may have
        changed:
      </p>
      <ul className="panel-mono">
        {props.places.map((place, index) => {
          const note = noteOf(props.anchoring, index);

          return (
            <li key={`${place}:${index}`}>
              {place}
              {note !== null && <span className="panel-muted"> · {note}</span>}
            </li>
          );
        })}
      </ul>
      {checking && (
        <p className="panel-muted" role="status">
          Checking the new diff…
        </p>
      )}
      {outdated && (
        <p className="pr-failure" role="alert">
          The host refuses a review with a comment outside the diff. Keep editing and remove those
          comments first.
        </p>
      )}
      <div className="pr-review-actions">
        <button type="button" className="button" onClick={props.onKeep}>
          Keep editing
        </button>
        <button
          type="button"
          className="button primary"
          disabled={props.sending || outdated || checking}
          onClick={props.onSubmit}
        >
          Submit at the new commits
        </button>
      </div>
    </div>
  );
}
