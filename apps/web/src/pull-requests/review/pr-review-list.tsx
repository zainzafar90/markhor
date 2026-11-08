import { useState, type ReactElement } from "react";

import { CloseIcon } from "../../art/icon.tsx";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import type { ReanchorState } from "../moved/pr-review-reanchor-state.ts";
import { placeOf } from "./pr-review-gate.ts";
import { isOutdated } from "./pr-review-mark.ts";

const NOT_HERE = "Open the Files tab to see it.";

function jump(path: string): boolean {
  const target = document.getElementById(`diff-${path}`);

  target?.scrollIntoView({ block: "start" });

  return target !== null;
}

/* the pending line comments, each removable */
export function PrReviewList(props: {
  comments: readonly PrLineComment[];
  disabled: boolean;
  anchoring: ReanchorState;
  onRemove(index: number): void;
}): ReactElement | null {
  const [note, setNote] = useState<string | null>(null);

  if (props.comments.length === 0) {
    return null;
  }

  return (
    <>
      <ul className="pr-review-list" aria-label="Pending line comments">
        {props.comments.map((comment, index) => (
          <li key={`${placeOf(comment)}:${index}`} className="pr-review-item">
            <button
              type="button"
              className="pr-review-where panel-mono"
              onClick={() => setNote(jump(comment.path) ? null : NOT_HERE)}
            >
              {placeOf(comment)}
            </button>
            {isOutdated(props.anchoring, index) && <span className="pr-tag">outdated</span>}
            <span className="pr-review-text">{comment.body}</span>
            <button
              type="button"
              className="icon-button"
              aria-label={`Remove the comment on ${placeOf(comment)}`}
              disabled={props.disabled}
              onClick={() => props.onRemove(index)}
            >
              <CloseIcon size={12} />
            </button>
          </li>
        ))}
      </ul>
      {note !== null && (
        <p className="panel-muted" role="status">
          {note}
        </p>
      )}
    </>
  );
}
