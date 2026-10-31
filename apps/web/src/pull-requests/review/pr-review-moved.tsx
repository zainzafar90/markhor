import type { ReactElement } from "react";

/* the lines may have moved since the comments were written */
export function PrReviewMoved(props: {
  places: readonly string[];
  sending: boolean;
  onSubmit(): void;
  onKeep(): void;
}): ReactElement {
  return (
    <div className="pr-review-moved" role="alertdialog" aria-label="New commits since you started">
      <p>
        The pull request has new commits since these comments were written. Their lines may have
        changed:
      </p>
      <ul className="panel-mono">
        {props.places.map((place, index) => (
          <li key={`${place}:${index}`}>{place}</li>
        ))}
      </ul>
      <div className="pr-review-actions">
        <button type="button" className="button" onClick={props.onKeep}>
          Keep editing
        </button>
        <button
          type="button"
          className="button primary"
          disabled={props.sending}
          onClick={props.onSubmit}
        >
          Submit at the new commits
        </button>
      </div>
    </div>
  );
}
