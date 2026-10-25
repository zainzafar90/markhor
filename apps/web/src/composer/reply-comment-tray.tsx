import type { ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import type { ReplyComment } from "../reply-comments/reply-comment-format.ts";
import { replyTray, useReplyComments } from "../reply-comments/use-reply-comments.ts";
import "../styles/reply-comments.css";

const OPENING_CHARS = 80;

export function quoteOpening(item: ReplyComment): string {
  const line = item.quote.split("\n").find((part) => part.trim() !== "") ?? "";
  const label = item.source ? `${item.source.path}:${item.source.from} ` : "";
  const clipped = line.length > OPENING_CHARS ? `${line.slice(0, OPENING_CHARS)}…` : line;

  return `${label}${clipped}`;
}

function TrayItem(props: { item: ReplyComment; onRemove(): void }): ReactElement {
  const { item } = props;
  const opening = quoteOpening(item);

  return (
    <li className="reply-tray-item">
      <details>
        <summary title={item.quote}>
          <span className="reply-tray-quote">{opening}</span>
          {item.comment !== "" && <span className="reply-tray-note">{item.comment}</span>}
        </summary>
        <blockquote className="reply-tray-full">{item.quote}</blockquote>
        {item.comment !== "" && <p className="reply-tray-comment">{item.comment}</p>}
      </details>
      <button
        type="button"
        className="reply-tray-remove"
        aria-label={`Remove comment on ${opening}`}
        onClick={props.onRemove}
      >
        <CloseIcon size={12} />
      </button>
    </li>
  );
}

/* above the attachment tiles; per device */
export function ReplyCommentTray(props: { conversationId: string }): ReactElement | null {
  const { conversationId } = props;
  const items = useReplyComments(conversationId);

  if (items.length === 0) {
    return null;
  }

  return (
    <section className="reply-tray" aria-label="Comments to send" data-testid="reply-tray">
      <p className="reply-tray-count" role="status">
        {items.length === 1 ? "1 comment" : `${items.length} comments`}
      </p>
      <ul>
        {items.map((item) => (
          <TrayItem
            key={item.id}
            item={item}
            onRemove={() => replyTray.remove(conversationId, item.id)}
          />
        ))}
      </ul>
    </section>
  );
}
