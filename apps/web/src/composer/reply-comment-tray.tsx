import type { ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import type { ReplyComment } from "../reply-comments/reply-comment-format.ts";
import { dropComments, useReplyComments } from "../reply-comments/use-reply-comments.ts";
import "../styles/reply-comments.css";

const OPENING_CHARS = 80;

function itemLabel(item: ReplyComment): string {
  if (item.terminal) {
    return `${item.terminal.label}:${item.terminal.from} `;
  }

  return item.source ? `${item.source.path}:${item.source.from} ` : "";
}

function quoteOpening(item: ReplyComment): string {
  const line = item.quote.split("\n").find((part) => part.trim() !== "") ?? "";
  const label = itemLabel(item);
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
        aria-label={`Remove ${opening}`}
        onClick={props.onRemove}
      >
        <CloseIcon size={12} />
      </button>
    </li>
  );
}

function countText(items: readonly ReplyComment[]): string {
  const noun = items.every((item) => item.terminal) ? "terminal selection" : "comment";

  return items.length === 1 ? `1 ${noun}` : `${items.length} ${noun}s`;
}

/* above the attachment tiles; per device */
export function ReplyCommentTray(props: { conversationId: string }): ReactElement | null {
  const { conversationId } = props;
  const items = useReplyComments(conversationId);

  if (items.length === 0) {
    return null;
  }

  return (
    <section
      className="reply-tray"
      aria-label="Comments and terminal output to send"
      data-testid="reply-tray"
    >
      <p className="reply-tray-count" role="status">
        {countText(items)}
      </p>
      <ul>
        {items.map((item) => (
          <TrayItem
            key={item.id}
            item={item}
            onRemove={() => dropComments(conversationId, [item.id])}
          />
        ))}
      </ul>
    </section>
  );
}
