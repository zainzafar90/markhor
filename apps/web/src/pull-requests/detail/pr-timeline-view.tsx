import type { ReactElement } from "react";

import type {
  PrConversation,
  PrReviewVerdict,
} from "../../contract/git/pull-request-conversation-contract.ts";
import { PrCommentTools } from "../thread/pr-comment-tools.tsx";
import { PrAuthorLine, PrBody } from "../thread/pr-comment-view.tsx";
import { PrReactionBar } from "../reaction/pr-reaction-bar.tsx";
import { CutNote } from "./pr-notices.tsx";
import { PrThreadCard } from "../thread/pr-thread-card.tsx";
import { buildTimeline, type TimelineItem } from "./pr-timeline.ts";
import "../../styles/pr-timeline.css";

const VERDICTS: Record<PrReviewVerdict, string> = {
  approved: "approved",
  changes_requested: "requested changes",
  commented: "reviewed",
  dismissed: "review dismissed",
};

function Item(props: { item: TimelineItem; now: number }): ReactElement {
  const { item, now } = props;

  if (item.kind === "comment") {
    const { comment } = item;

    return (
      <li className="pr-comment">
        <PrAuthorLine
          author={comment.author}
          bot={false}
          at={comment.created_at}
          url={comment.url}
          now={now}
        />
        <PrBody slot={`pr-comment-${comment.id}`} text={comment.body} cut={comment.body_cut} />
        <PrCommentTools comment={comment} />
      </li>
    );
  }

  if (item.kind === "review") {
    const { review } = item;

    return (
      <li className="pr-comment pr-review" data-verdict={review.verdict}>
        <PrAuthorLine
          author={review.author}
          bot={review.bot}
          at={review.submitted_at}
          url={null}
          now={now}
          extra={VERDICTS[review.verdict]}
        />
        {review.body !== "" && (
          <PrBody slot={`pr-review-${review.id}`} text={review.body} cut={review.body_cut} />
        )}
        <PrReactionBar subject={{ kind: "review", id: review.id }} reactions={review.reactions} />
      </li>
    );
  }

  if (item.kind === "thread") {
    return (
      <li>
        <PrThreadCard thread={item.thread} now={now} />
      </li>
    );
  }

  if (item.kind === "bots") {
    return (
      <li>
        <details className="pr-fold">
          <summary>{item.comments.length} bot comments</summary>
          {item.comments.map((comment) => (
            <div key={comment.id} className="pr-comment">
              <PrAuthorLine
                author={comment.author}
                bot
                at={comment.created_at}
                url={comment.url}
                now={now}
              />
              <PrBody slot={`pr-bot-${comment.id}`} text={comment.body} cut={comment.body_cut} />
            </div>
          ))}
        </details>
      </li>
    );
  }

  return (
    <li>
      <details className="pr-fold">
        <summary>{item.threads.length} resolved threads</summary>
        {item.threads.map((thread) => (
          <PrThreadCard key={thread.id} thread={thread} now={now} />
        ))}
      </details>
    </li>
  );
}

function hidden(shown: number, total: number): number {
  return Math.max(0, total - shown);
}

export function PrTimelineView(props: {
  conversation: PrConversation;
  url: string;
  now: number;
}): ReactElement {
  const { conversation } = props;
  const items = buildTimeline(conversation);
  const reviews = hidden(conversation.reviews_cut.shown, conversation.reviews_cut.total);

  return (
    <>
      {items.length === 0 ? (
        <p className="panel-muted">No conversation yet.</p>
      ) : (
        <ol className="pr-timeline">
          {items.map((item, index) => (
            <Item key={index} item={item} now={props.now} />
          ))}
        </ol>
      )}
      <CutNote label="comments" cut={conversation.comments_cut} url={props.url} />
      <CutNote label="review threads" cut={conversation.threads_cut} url={props.url} />
      {reviews > 0 && (
        <p className="diff-notice" role="note">
          {reviews} {reviews === 1 ? "review" : "reviews"} not shown
        </p>
      )}
    </>
  );
}
