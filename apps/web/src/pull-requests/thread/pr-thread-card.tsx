import type { ReactElement } from "react";

import { PHONE_MAX_PX } from "../../shell/use-shell-width.ts";
import type { PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import { PrAuthorLine, PrBody } from "./pr-comment-view.tsx";
import { PrThreadActions } from "./pr-thread-actions.tsx";

function onPhone(): boolean {
  return typeof window.matchMedia === "function"
    ? window.matchMedia(`(max-width: ${PHONE_MAX_PX}px)`).matches
    : false;
}

export function threadWhere(thread: PrThread): string {
  return thread.line === null ? thread.path : `${thread.path}:${thread.line}`;
}

function hiddenReplies(thread: PrThread): number {
  return Math.max(0, thread.comments_cut.total - thread.comments_cut.shown);
}

export function PrThreadCard(props: {
  thread: PrThread;
  now: number;
  label?: string;
  compact?: boolean;
}): ReactElement {
  const { thread } = props;
  const replies = Math.max(0, thread.comments.length - 1);
  const more = hiddenReplies(thread);
  const tags = [
    props.label,
    thread.outdated ? "outdated" : null,
    thread.resolved ? "resolved" : null,
  ];

  return (
    <details className="pr-thread" open={!(props.compact === true && onPhone())}>
      <summary>
        <span className="panel-mono">{threadWhere(thread)}</span>
        {tags.map(
          (tag) =>
            tag && (
              <span key={tag} className="pr-tag">
                {tag}
              </span>
            ),
        )}
        <span className="panel-muted">
          {replies === 0 ? "no replies" : `${replies} ${replies === 1 ? "reply" : "replies"}`}
        </span>
      </summary>
      {thread.comments.map((comment) => (
        <div key={comment.id} className="pr-comment">
          <PrAuthorLine
            author={comment.author}
            bot={comment.bot}
            at={comment.created_at}
            url={comment.url}
            now={props.now}
          />
          <PrBody slot={`pr-thread-${comment.id}`} text={comment.body} cut={comment.body_cut} />
        </div>
      ))}
      {more > 0 && (
        <p className="panel-muted" role="note">
          {more} more {more === 1 ? "reply" : "replies"} not shown
        </p>
      )}
      <PrThreadActions thread={thread} />
    </details>
  );
}
