import { use, useEffect, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import { uuidV7 } from "../../api/uuid-v7.ts";
import type { LineBoxInput } from "../../git/diff-line-extension.ts";
import { CommentTargetContext } from "../../reply-comments/comment-target-context.ts";
import { replyTray } from "../../reply-comments/use-reply-comments.ts";
import { agentComment } from "../review/pr-review-agent.ts";
import { REVIEW_BUSY } from "../review/pr-review-edit.ts";
import { reviewAnchor } from "../review/pr-review-lines.ts";
import { usePrReview } from "../review/pr-review-context.ts";
import "../../styles/reply-comment-popover.css";

const NEEDS_TEXT = "Write the comment first.";
const NO_LINE = "That selection has no line GitHub can take a comment on.";

/* plain enter stays a newline */
function lineBoxKey(event: KeyboardEvent<HTMLTextAreaElement>): "review" | "cancel" | null {
  if (event.nativeEvent.isComposing || event.keyCode === 229) {
    return null;
  }

  if (event.key === "Escape") {
    return "cancel";
  }

  return event.key === "Enter" && (event.ctrlKey || event.metaKey) ? "review" : null;
}

export function PrLineBox(props: LineBoxInput): ReactElement {
  const review = usePrReview();
  const chat = use(CommentTargetContext);
  const [error, setError] = useState<string | null>(null);
  const input = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    input.current?.focus({ preventScroll: true });
  }, []);

  function toReview(): void {
    const text = (input.current?.value ?? "").trim();
    const anchor = reviewAnchor(props.lines, props.anchor, props.head);

    if (text === "") {
      setError(NEEDS_TEXT);

      return;
    }

    if (anchor === null) {
      setError(NO_LINE);

      return;
    }

    const result = review.add({ path: props.path, ...anchor, body: text });

    if (result.kind === "added") {
      props.close();

      return;
    }

    setError(result.message);
  }

  async function toAgent(): Promise<void> {
    const item = agentComment({
      id: uuidV7(),
      lines: props.lines,
      a: props.anchor,
      b: props.head,
      path: props.path,
      text: input.current?.value ?? "",
    });

    if (chat === null || item === null) {
      setError(NO_LINE);

      return;
    }

    const result = await replyTray.add(chat, item);

    if (result.kind === "added") {
      props.close();

      return;
    }

    setError(result.message);
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    const action = lineBoxKey(event);

    if (action === null) {
      return;
    }

    event.preventDefault();

    if (action === "cancel") {
      props.close();

      return;
    }

    toReview();
  }

  return (
    <div className="reply-box" role="dialog" aria-label="Comment on selection">
      <blockquote className="reply-box-quote">{props.quote}</blockquote>
      <textarea
        ref={input}
        className="reply-box-input"
        rows={2}
        defaultValue={props.draft}
        onChange={(event) => props.onDraft(event.currentTarget.value)}
        placeholder="Comment"
        aria-label="Comment"
        onKeyDown={onKeyDown}
      />
      {error !== null && (
        <p role="alert" className="message-error">
          {error}
        </p>
      )}
      {review.posting && <p role="status">{REVIEW_BUSY}</p>}
      <div className="reply-box-actions">
        <button type="button" className="button" onClick={props.close}>
          Cancel
        </button>
        {chat !== null && (
          <button type="button" className="button" onClick={toAgent}>
            Add to agent
          </button>
        )}
        <button
          type="button"
          className="button primary"
          disabled={review.posting}
          onClick={toReview}
        >
          Add to review
        </button>
      </div>
    </div>
  );
}
