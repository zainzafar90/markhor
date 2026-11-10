import { useState, type ReactElement } from "react";

import type { PrVerdict } from "../../contract/git/pull-request-write-contract.ts";
import { usePrReview } from "./pr-review-context.ts";
import {
  gateReason,
  movedComments,
  reviewWrite,
  verdictOf,
  VERDICT_LABELS,
} from "./pr-review-gate.ts";
import { PrReviewList } from "./pr-review-list.tsx";
import { PrReviewMoved } from "./pr-review-moved.tsx";
import { useReanchor } from "../moved/pr-review-reanchor-state.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import { usePrWriter } from "../write/pr-write-state.ts";

const VERDICTS: readonly PrVerdict[] = ["comment", "approve", "request_changes"];

/* failure keeps the draft; never retries */
export function PrReviewForm(props: { onDone(): void }): ReactElement {
  const scope = usePrScope();
  const review = usePrReview();
  const writer = usePrWriter();
  const [asking, setAsking] = useState(false);
  const { draft } = review;
  const verdict = verdictOf(draft);
  const sending = review.posting || writer.state.kind === "sending";
  const gate = gateReason(verdict, draft.text, review.comments.length);
  const moved = movedComments(draft, scope.head);
  const anchoring = useReanchor(review.comments, moved !== null);
  const blocked = gate ?? (scope.online ? null : `${scope.envLabel} is offline.`);

  async function submit(): Promise<void> {
    setAsking(false);

    const posted = await review.post((revision) =>
      writer.send(reviewWrite(draft), scope.head, revision),
    );

    if (!posted) {
      return;
    }

    writer.reset();
    props.onDone();
  }

  return (
    <div className="pr-review-body">
      <fieldset className="pr-review-verdicts" disabled={sending}>
        <legend className="visually-hidden">Review verdict</legend>
        {VERDICTS.map((each) => (
          <label key={each} className="pr-review-verdict">
            <input
              type="radio"
              name="pr-review-verdict"
              checked={verdict === each}
              onChange={() => review.setVerdict(each)}
            />
            {VERDICT_LABELS[each]}
          </label>
        ))}
      </fieldset>
      <textarea
        className="input pr-review-summary"
        rows={3}
        aria-label="Review summary"
        placeholder={verdict === "approve" ? "Summary (optional)" : "Summary"}
        value={draft.text}
        disabled={sending}
        onChange={(event) => review.setSummary(event.target.value)}
      />
      <PrReviewList
        comments={review.comments}
        disabled={sending}
        anchoring={anchoring}
        onRemove={review.remove}
      />
      {asking && moved !== null ? (
        <PrReviewMoved
          places={moved}
          anchoring={anchoring}
          sending={sending || blocked !== null}
          onSubmit={() => void submit()}
          onKeep={() => setAsking(false)}
        />
      ) : (
        <div className="pr-review-actions">
          <button
            type="button"
            className="button"
            disabled={sending}
            onClick={() => {
              void review.discard();
              props.onDone();
            }}
          >
            Discard review
          </button>
          <button
            type="button"
            className="button primary"
            disabled={blocked !== null || sending}
            title={blocked ?? undefined}
            onClick={() => (moved === null ? void submit() : setAsking(true))}
          >
            {sending ? "Submitting…" : "Submit review"}
          </button>
        </div>
      )}
      {sending && (
        <p className="panel-muted" role="status" aria-busy="true">
          Waiting for GitHub…
        </p>
      )}
      <div className="pr-failure-slot">
        {writer.state.kind === "failed" && (
          <p className="pr-failure" role="alert">
            {writer.state.message}
          </p>
        )}
        {review.saveError !== null && (
          <p className="pr-failure" role="alert">
            {review.saveError}
          </p>
        )}
      </div>
    </div>
  );
}
