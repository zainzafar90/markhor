import { useState, type ReactElement } from "react";

import { usePrReview } from "./pr-review-context.ts";
import { PrReviewForm } from "./pr-review-form.tsx";
import "../../styles/pr-review.css";

function countText(count: number): string {
  if (count === 0) {
    return "Review";
  }

  return `Review · ${count} ${count === 1 ? "comment" : "comments"}`;
}

/* a bar while there is nothing; a bottom sheet on a phone once there is */
export function PrReviewTray(): ReactElement {
  const review = usePrReview();
  const [open, setOpen] = useState(false);
  const { draft, comments } = review;
  const started = comments.length > 0 || draft.text.trim() !== "" || draft.verdict !== null;
  const expanded = open;

  return (
    <section
      className={`pr-review${started ? " pr-review-started" : ""}`}
      aria-label="Review"
      data-testid="pr-review"
    >
      <div className="pr-review-head">
        <button
          type="button"
          className="button small"
          aria-expanded={expanded}
          onClick={() => setOpen(!open)}
        >
          {started ? countText(comments.length) : "Start a review"}
        </button>
        {started && !expanded && (
          <span className="panel-muted">{review.saved ? "Draft saved" : "Saving the draft…"}</span>
        )}
      </div>
      {expanded && <PrReviewForm onDone={() => setOpen(false)} />}
    </section>
  );
}
